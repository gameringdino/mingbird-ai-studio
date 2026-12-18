use std::time::Duration;
use studio_core::{model::WorkerSpec, Core};

fn temp_store(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "studio-core-{}-{}.json",
        name,
        uuid::Uuid::new_v4()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

fn line_count(path: &std::path::PathBuf) -> usize {
    std::fs::read_to_string(path)
        .map(|text| text.lines().count())
        .unwrap_or(0)
}

/// Wait until the worker reaches `status`, or the deadline passes.
///
/// The worker row is only updated when the manager pumps, so this wait pumps
/// as well: a fixed sleep can outrun the spawn on a loaded machine, and a read
/// without a pump never sees the late update at all. Returns whether the
/// status was reached.
fn wait_for_worker_status(
    core: &mut Core,
    id: &str,
    status: &str,
    timeout: Duration,
) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        core.pump().unwrap();
        let reached = core
            .workers()
            .iter()
            .any(|w| w.id == id && w.status == status);
        if reached {
            return true;
        }
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Wait until the worker row carries the spawned process id, and return it.
///
/// The manager publishes the pid when it starts the worker, but a spawn can
/// outlast that start-up wait; the late pid is then recorded by the next pump.
fn wait_for_worker_pid(core: &mut Core, id: &str, timeout: Duration) -> u32 {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        core.pump().unwrap();
        let worker = core.workers().into_iter().find(|w| w.id == id).unwrap();
        if let Some(pid) = worker.pid {
            return pid;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "worker {id} should record its pid within {timeout:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Wait until the worker row carries the pid and the process start time.
fn wait_for_worker_pid_and_start(core: &mut Core, id: &str, timeout: Duration) -> (u32, u64) {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        core.pump().unwrap();
        let worker = core.workers().into_iter().find(|w| w.id == id).unwrap();
        if let Some(pid) = worker.pid {
            return match worker.pid_started {
                Some(started) => (pid, started),
                // The pid and its start time are published together, so a pid
                // without a start time means the library could not read the
                // creation time of the process.
                None => panic!(
                    "worker {id} recorded pid {pid} without a start time; \
                     the library did not record it"
                ),
            };
        }
        assert!(
            std::time::Instant::now() < deadline,
            "worker {id} should record its pid and start time within {timeout:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn native_execution_queue_caps_at_three_and_waits_for_dependencies() {
    let path = temp_store("queue");
    let gate = temp_store("queue-gate");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session("queue test", temp_store("workspace").display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "run queued jobs").unwrap();

    // Keep independent workers alive until the assertions have run. A fast
    // exit-0 fixture races with submission and cannot prove the worker cap.
    let gate_path = gate.display().to_string().replace('\'', "''");
    let command = format!(
        "while (-not (Test-Path -LiteralPath '{}')) {{ Start-Sleep -Milliseconds 50 }}",
        gate_path
    );
    let held = |title: &str| {
        WorkerSpec::new(
            &turn.id,
            title,
            "powershell.exe",
            vec![
                "-NoProfile".into(),
                "-NonInteractive".into(),
                "-Command".into(),
                command.clone(),
            ],
        )
    };
    let quick =
        |title: &str| WorkerSpec::new(&turn.id, title, "cmd", vec!["/C".into(), "exit 0".into()]);
    let a = core.submit_worker(&turn.id, held("prerequisite")).unwrap();
    let mut b_spec = quick("dependent");
    b_spec.depends_on = Some(a.clone());
    let b = core.submit_worker(&turn.id, b_spec).unwrap();
    let c = core.submit_worker(&turn.id, held("independent 1")).unwrap();
    let d = core.submit_worker(&turn.id, held("independent 2")).unwrap();
    let e = core
        .submit_worker(&turn.id, quick("independent 3"))
        .unwrap();
    core.pump().unwrap();
    let snapshot = core.workers();
    let status = |id: &str| {
        snapshot
            .iter()
            .find(|w| w.id == id)
            .unwrap()
            .status
            .as_str()
    };
    let count = core.running_count();
    // Release all owned test children before any assertion can panic.
    std::fs::write(&gate, b"release").unwrap();
    assert_eq!(count, 3);
    assert_eq!(status(&a), "running");
    assert_eq!(status(&c), "running");
    assert_eq!(status(&d), "running");
    assert_eq!(status(&b), "queued", "dependency must settle first");
    assert_eq!(status(&e), "queued", "fourth runnable worker must wait");

    assert!(core.wait_idle(Duration::from_secs(15)).unwrap());
    let ws = core.workers();
    assert_eq!(ws.iter().filter(|w| w.status == "succeeded").count(), 5);
    let prerequisite = ws.iter().find(|w| w.id == a).unwrap();
    let dependent = ws.iter().find(|w| w.id == b).unwrap();
    assert!(dependent.started_at.unwrap() >= prerequisite.ended_at.unwrap());
    assert_eq!(ws.iter().find(|w| w.id == c).unwrap().attempt, 1);
    assert_eq!(dependent.attempt, 1);
    let turns = core.turns();
    let turn = turns.iter().find(|t| t.id == turn.id).unwrap();
    assert_eq!(turn.status, "succeeded");
}

#[test]
fn stop_and_resume_reuses_the_same_worker_without_duplicate_execution() {
    let path = temp_store("resume");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session("resume test", temp_store("workspace").display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "stop resume").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "long",
        "cmd",
        vec!["/C".into(), "ping -n 4 127.0.0.1 >nul".into()],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(core.stop_worker(&id).unwrap(), "canceled");
    assert!(core.wait_idle(Duration::from_secs(5)).unwrap());
    let workers = core.workers();
    let canceled = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(canceled.status, "canceled");
    assert_eq!(canceled.attempt, 1);

    core.resume_worker(&id).unwrap();
    assert!(core.wait_idle(Duration::from_secs(10)).unwrap());
    let workers = core.workers();
    let resumed = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(resumed.status, "succeeded");
    assert_eq!(resumed.attempt, 2);
    assert_eq!(
        workers.len(),
        1,
        "resume must not create a duplicate worker id"
    );
    let turns = core.turns();
    let turn = turns.iter().find(|t| t.id == turn.id).unwrap();
    assert_eq!(turn.status, "succeeded");
}

#[test]
fn recovery_marks_incomplete_work_without_replaying() {
    let path = temp_store("recovery");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session(
            "recovery test",
            temp_store("workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "interrupted turn").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "long",
        "cmd",
        vec!["/C".into(), "ping -n 4 127.0.0.1 >nul".into()],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(core.stop_worker(&id).unwrap(), "canceled");
    let msg = core.recover_session(&session.id).unwrap();
    assert!(msg.contains("no replay"), "{msg}");
    let turns = core.turns();
    let turn = turns.iter().find(|t| t.id == turn.id).unwrap();
    assert_eq!(turn.status, "failed");
    assert_eq!(
        core.workers().len(),
        1,
        "recovery must not create replacement work"
    );
    assert_eq!(core.sessions()[0].status, "ready");
}

#[test]
fn bounded_output_is_capped_without_losing_the_exit_status() {
    let path = temp_store("bounded-output");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session(
            "bounded output",
            temp_store("workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "cap output").unwrap();
    let mut spec = WorkerSpec::new(
        &turn.id,
        "chatty",
        "cmd",
        vec!["/C".into(), "for /L %i in (1,1,50000) do @echo line".into()],
    );
    spec.max_output_bytes = 4096;
    spec.timeout_ms = 10_000;
    let id = core.submit_worker(&turn.id, spec).unwrap();
    assert!(core.wait_idle(Duration::from_secs(15)).unwrap());
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "succeeded");
    assert!(worker.stdout_truncated, "output storage must stay bounded");
    assert!(
        worker.stdout.len() <= 4096,
        "stdout={} bytes",
        worker.stdout.len()
    );
    assert_eq!(worker.attempts.len(), 1);
    assert!(worker.attempts[0].stdout_truncated);
    assert_eq!(worker.attempts[0].stdout_bytes, worker.stdout.len() as u64);
}

#[test]
fn idle_timeout_is_an_actionable_execution_failure() {
    let path = temp_store("idle-timeout");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session("idle test", temp_store("workspace").display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "stall detection").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "silent",
        "powershell.exe",
        vec![
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            "Start-Sleep -Seconds 5".into(),
        ],
    );
    let mut spec = spec;
    spec.idle_timeout_ms = 300;
    spec.timeout_ms = 5_000;
    let id = core.submit_worker(&turn.id, spec).unwrap();
    let started = std::time::Instant::now();
    assert!(core.wait_idle(Duration::from_secs(5)).unwrap());
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "idle timeout should fire well before the wall-clock budget"
    );
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "failed");
    assert!(worker.idle_timeout);
    assert!(
        worker
            .last_error
            .as_deref()
            .unwrap_or("")
            .contains("no output"),
        "{:?}",
        worker.last_error
    );
    assert!(worker.attempts[0].idle_timeout);
    assert_eq!(worker.attempts[0].exit_code, None);
}

#[test]
fn repetition_is_detected_and_recorded_on_the_receipt() {
    let path = temp_store("repetition");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session(
            "repetition test",
            temp_store("workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "repeat detection").unwrap();
    let mut spec = WorkerSpec::new(
        &turn.id,
        "looping",
        "cmd",
        vec!["/C".into(), "for /L %i in (1,1,200) do @echo same".into()],
    );
    spec.repetition_threshold = 20;
    spec.timeout_ms = 10_000;
    let id = core.submit_worker(&turn.id, spec).unwrap();
    assert!(core.wait_idle(Duration::from_secs(15)).unwrap());
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert!(worker.repetition_detected);
    assert!(
        worker.repetition_detail.contains("consecutive repetitions"),
        "{:?}",
        worker.repetition_detail
    );
    assert_eq!(worker.attempts.len(), 1);
    assert!(worker.attempts[0].repetition_detected);
    assert!(worker.attempts[0]
        .repetition_detail
        .contains("consecutive repetitions"));
}

#[test]
fn externally_killed_worker_records_a_terminal_attempt() {
    let path = temp_store("external-kill");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session(
            "external kill",
            temp_store("workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "external kill").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "long",
        "cmd",
        vec!["/C".into(), "ping -n 30 127.0.0.1 >nul".into()],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();
    let pid = wait_for_worker_pid(&mut core, &id, Duration::from_secs(30));
    let status = std::process::Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .status()
        .unwrap();
    assert!(status.success(), "taskkill failed: {status}");
    assert!(core.wait_idle(Duration::from_secs(10)).unwrap());
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "failed");
    assert_eq!(worker.attempts.len(), 1);
    assert_eq!(worker.attempts[0].attempt, 1);
    assert_eq!(worker.attempts[0].pid, Some(pid));
    assert!(worker.attempts[0].ended_at > 0);
}

#[test]
fn stale_running_worker_is_reconciled_without_replay() {
    let path = temp_store("stale-worker");
    let _session_id = {
        let mut core = Core::open(&path).unwrap();
        let session = core
            .create_session("stale test", temp_store("workspace").display().to_string())
            .unwrap();
        let turn = core.create_turn(&session.id, "stale worker").unwrap();
        let spec = WorkerSpec::new(
            &turn.id,
            "long",
            "cmd",
            vec!["/C".into(), "ping -n 30 127.0.0.1 >nul".into()],
        );
        let id = core.submit_worker(&turn.id, spec).unwrap();
        let pid = wait_for_worker_pid(&mut core, &id, Duration::from_secs(30));
        let status = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status()
            .unwrap();
        assert!(status.success());
        session.id
    };
    // Dropping Core simulates an app restart; the child was killed but the
    // persisted worker still says running until the new process reconciles it.
    let core = Core::open(&path).unwrap();
    assert_eq!(core.last_recovery.interrupted_workers, 1);
    assert_eq!(core.last_recovery.interrupted_turns, 1);
    assert_eq!(core.last_recovery.blocked_sessions, 1);
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.status == "interrupted").unwrap();
    assert!(
        worker
            .attempts
            .last()
            .and_then(|r| r.error.as_ref())
            .map(|e| e.contains("not replayed"))
            .unwrap_or(false),
        "stale receipt must explain the uncertain outcome"
    );
    let turns = core.turns();
    assert_eq!(
        turns
            .iter()
            .find(|t| t.id == worker.turn_id)
            .unwrap()
            .status,
        "interrupted"
    );
    assert_eq!(core.sessions()[0].status, "blocked");
}

#[test]
fn second_instance_is_locked_and_first_releases_the_lock() {
    let path = temp_store("lock");
    let first = Core::open(&path).unwrap();
    let second = Core::open(&path);
    assert!(second.is_err(), "a second live instance must be rejected");
    drop(first);
    let core = Core::open(&path).unwrap();
    assert_eq!(core.last_recovery.interrupted_workers, 0);
    drop(core);
}

#[test]
fn stale_lock_is_reclaimed_after_process_exit() {
    let path = temp_store("stale-lock");
    std::fs::write(path.with_extension("lock"), "999999\n0\n").unwrap();
    let core = Core::open(&path).unwrap();
    assert_eq!(core.last_recovery.interrupted_workers, 0);
    drop(core);
}

#[test]
fn shutdown_stops_active_workers_and_releases_the_store() {
    let path = temp_store("shutdown");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session(
            "shutdown test",
            temp_store("shutdown-workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "shutdown worker").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "long",
        "cmd",
        vec!["/C".into(), "ping -n 30 127.0.0.1 >nul".into()],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();
    assert!(
        wait_for_worker_status(&mut core, &id, "running", Duration::from_secs(30)),
        "worker should reach running state"
    );
    assert!(core.shutdown().unwrap().contains("shutdown complete"));
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "canceled");
    drop(core);
    let reopened = Core::open(&path).unwrap();
    assert_eq!(reopened.last_recovery.interrupted_workers, 0);
}

#[test]
fn workspace_rejects_cwd_outside_the_authorized_root() {
    let root = temp_store("workspace-root");
    let outside = temp_store("workspace-outside");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    let mut core = Core::open(temp_store("workspace-deny")).unwrap();
    let session = core
        .create_session("workspace deny", root.display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "deny escape").unwrap();
    let mut spec = WorkerSpec::new(
        &turn.id,
        "outside",
        "cmd",
        vec!["/C".into(), "echo should-not-run".into()],
    );
    spec.workspace = Some(root.display().to_string());
    spec.cwd = Some(outside.display().to_string());
    let id = core.submit_worker(&turn.id, spec).unwrap();
    assert!(core.wait_idle(Duration::from_secs(5)).unwrap());
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "failed");
    assert!(
        worker
            .last_error
            .as_deref()
            .unwrap_or("")
            .contains("outside authorized"),
        "{:?}",
        worker.last_error
    );
    assert!(
        !worker.stdout.contains("should-not-run"),
        "rejected command must not execute"
    );
}

#[test]
fn workspace_allows_a_command_inside_the_root() {
    let root = temp_store("workspace-ok");
    std::fs::create_dir_all(&root).unwrap();
    let mut core = Core::open(temp_store("workspace-allow")).unwrap();
    let session = core
        .create_session("workspace allow", root.display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "allow inside").unwrap();
    let mut spec = WorkerSpec::new(
        &turn.id,
        "inside",
        if cfg!(windows) { "cmd" } else { "sh" },
        if cfg!(windows) {
            vec!["/C".into(), "echo inside-ok".into()]
        } else {
            vec!["-c".into(), "echo inside-ok".into()]
        },
    );
    spec.workspace = Some(root.display().to_string());
    let id = core.submit_worker(&turn.id, spec).unwrap();
    assert!(core.wait_idle(Duration::from_secs(10)).unwrap());
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "succeeded");
    assert!(worker.stdout.contains("inside-ok"));
}

#[cfg(unix)]
#[test]
fn workspace_rejects_symlink_escape() {
    let root = temp_store("workspace-symlink-root");
    let outside = temp_store("workspace-symlink-outside");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
    let mut core = Core::open(&temp_store("workspace-symlink")).unwrap();
    let session = core
        .create_session("workspace symlink", root.display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "symlink escape").unwrap();
    let mut spec = WorkerSpec::new(
        &turn.id,
        "symlink",
        "sh",
        vec!["-c".into(), "echo should-not-run".into()],
    );
    spec.workspace = Some(root.display().to_string());
    spec.cwd = Some(root.join("link").display().to_string());
    let id = core.submit_worker(&turn.id, spec).unwrap();
    assert!(core.wait_idle(Duration::from_secs(5)).unwrap());
    let worker = core.workers().iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "failed");
    assert!(
        worker
            .last_error
            .as_deref()
            .unwrap_or("")
            .contains("outside authorized"),
        "{:?}",
        worker.last_error
    );
}

#[cfg(windows)]
#[test]
fn pause_queued_worker_and_resume_requeues_it() {
    let path = temp_store("pause-queue");
    let mut core = Core::open(path).unwrap();
    let session = core
        .create_session(
            "pause queue test",
            temp_store("pause-queue-workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "queue pause").unwrap();
    let first_spec = WorkerSpec::new(
        &turn.id,
        "first",
        "cmd",
        vec!["/C".into(), "ping -n 10 127.0.0.1 >nul".into()],
    );
    let first = core.submit_worker(&turn.id, first_spec).unwrap();
    assert!(
        wait_for_worker_status(&mut core, &first, "running", Duration::from_secs(30)),
        "first worker should start"
    );

    let mut second_spec = WorkerSpec::new(
        &turn.id,
        "second",
        "cmd",
        vec!["/C".into(), "echo second".into()],
    );
    second_spec.depends_on = Some(first.clone());
    let second = core.submit_worker(&turn.id, second_spec).unwrap();
    assert!(
        wait_for_worker_status(&mut core, &second, "queued", Duration::from_secs(30)),
        "dependent worker should queue"
    );

    core.pause_worker(&second).unwrap();
    assert_eq!(
        core.workers()
            .iter()
            .find(|w| w.id == second)
            .unwrap()
            .status,
        "paused"
    );
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        core.workers()
            .iter()
            .find(|w| w.id == second)
            .unwrap()
            .status,
        "paused",
        "queued worker must not start while paused"
    );

    core.resume_worker(&second).unwrap();
    assert_eq!(
        core.workers()
            .iter()
            .find(|w| w.id == second)
            .unwrap()
            .status,
        "queued"
    );
    assert!(core.wait_idle(Duration::from_secs(25)).unwrap());
    let workers = core.workers();
    assert_eq!(
        workers.iter().find(|w| w.id == first).unwrap().status,
        "succeeded"
    );
    assert_eq!(
        workers.iter().find(|w| w.id == second).unwrap().status,
        "succeeded"
    );
}

#[cfg(windows)]
#[test]
fn stdin_is_forwarded_to_a_running_worker() {
    let path = temp_store("stdin");
    let mut core = Core::open(path).unwrap();
    let session = core
        .create_session(
            "stdin test",
            temp_store("stdin-workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "stdin").unwrap();
    let script = "$line = [Console]::ReadLine(); Write-Output \"got:$line\"";
    let spec = WorkerSpec::new(
        &turn.id,
        "stdin",
        "powershell.exe",
        vec![
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            script.into(),
        ],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();
    assert!(
        wait_for_worker_status(&mut core, &id, "running", Duration::from_secs(30)),
        "worker should reach running state"
    );
    assert_eq!(core.write_stdin(&id, "hello\n").unwrap(), "sent");
    assert!(core.wait_idle(Duration::from_secs(10)).unwrap());
    let worker = core.workers();
    let worker = worker.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "succeeded");
    assert!(
        worker.stdout.contains("got:hello"),
        "stdout: {:?}",
        worker.stdout
    );
}

#[cfg(windows)]
#[test]
fn pause_suspends_execution_and_resume_continues() {
    let log = temp_store("pause-log");
    let script = format!(
        "$log='{}'; for ($i=0; $i -lt 80; $i++) {{ Add-Content -LiteralPath $log (Get-Date).ToString('O'); Start-Sleep -Milliseconds 100 }}",
        log.display().to_string().replace('\'', "''")
    );
    let mut core = Core::open(temp_store("pause")).unwrap();
    let session = core
        .create_session(
            "pause test",
            temp_store("pause-workspace").display().to_string(),
        )
        .unwrap();
    let turn = core.create_turn(&session.id, "pause resume").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "long",
        "powershell.exe",
        vec![
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            script,
        ],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();

    assert!(
        wait_for_worker_status(&mut core, &id, "running", Duration::from_secs(30)),
        "worker should reach running state"
    );
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while line_count(&log) == 0 && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        line_count(&log) > 0,
        "worker should produce output before pause"
    );

    core.pause_worker(&id).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    loop {
        let paused = core
            .workers()
            .iter()
            .find(|w| w.id == id)
            .map(|w| w.status == "paused")
            .unwrap_or(false);
        if paused || std::time::Instant::now() > deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    // Allow the suspension call to land before taking the baseline; writes
    // after this point would mean pause did not actually stop the process.
    std::thread::sleep(Duration::from_millis(500));
    let paused_count = line_count(&log);
    std::thread::sleep(Duration::from_millis(1_200));
    assert_eq!(
        paused_count,
        line_count(&log),
        "process must stop writing while paused"
    );

    core.resume_worker(&id).unwrap();
    assert!(core.wait_idle(Duration::from_secs(20)).unwrap());
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "succeeded");
    assert!(
        line_count(&log) > paused_count,
        "work must continue after resume"
    );
}

/// Submit a long worker, wait for its recorded pid, then drop the Core
/// (simulating a crash: the child keeps running) and return the store path,
/// the worker id and the recorded pid.
fn orphan_a_running_worker(name: &str) -> (std::path::PathBuf, String, u32) {
    let path = temp_store(name);
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session("orphan", temp_store("workspace").display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "orphan").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "long",
        "cmd",
        vec!["/C".into(), "ping -n 30 127.0.0.1 >nul".into()],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();
    let (pid, _started) =
        wait_for_worker_pid_and_start(&mut core, &id, Duration::from_secs(30));
    drop(core);
    (path, id, pid)
}

fn rewrite_worker(path: &std::path::Path, id: &str, edit: impl FnOnce(&mut serde_json::Value)) {
    let text = std::fs::read_to_string(path).unwrap();
    let mut disk: serde_json::Value = serde_json::from_str(&text).unwrap();
    let worker = disk["data"]["workers"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|w| w["id"] == id)
        .unwrap();
    edit(worker);
    std::fs::write(path, serde_json::to_string_pretty(&disk).unwrap()).unwrap();
}

fn last_receipt_error(core: &Core, id: &str) -> String {
    core.workers()
        .into_iter()
        .find(|w| w.id == id)
        .and_then(|w| w.attempts.last().and_then(|r| r.error.clone()))
        .unwrap_or_default()
}

#[test]
fn recovery_does_not_kill_a_process_that_reused_the_recorded_pid() {
    let (path, id, real_pid) = orphan_a_running_worker("pid-reuse");
    // An unrelated process now sits at the recorded PID: same number, but a
    // different creation time than the one recorded.
    let mut unrelated = std::process::Command::new("ping")
        .args(["-n", "30", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let unrelated_pid = unrelated.id();
    rewrite_worker(&path, &id, |w| {
        w["pid"] = serde_json::json!(unrelated_pid);
        w["pid_started"] = serde_json::json!(1u64);
    });

    let core = Core::open(&path).unwrap();
    let still_running = unrelated.try_wait().unwrap().is_none();
    let error = last_receipt_error(&core, &id);
    let _ = unrelated.kill();
    let _ = unrelated.wait();
    let _ = std::process::Command::new("taskkill")
        .args(["/PID", &real_pid.to_string(), "/T", "/F"])
        .status();

    assert!(
        still_running,
        "recovery must not terminate an unrelated process"
    );
    assert_eq!(core.last_recovery.interrupted_workers, 1);
    assert!(error.contains("already exited"), "{error}");
}

#[test]
fn recovery_leaves_a_pid_without_recorded_identity_running() {
    let (path, id, real_pid) = orphan_a_running_worker("pid-unknown");
    let mut unrelated = std::process::Command::new("ping")
        .args(["-n", "30", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let unrelated_pid = unrelated.id();
    // A record written before pid_started existed.
    rewrite_worker(&path, &id, |w| {
        w["pid"] = serde_json::json!(unrelated_pid);
        w.as_object_mut().unwrap().remove("pid_started");
    });

    let core = Core::open(&path).unwrap();
    let still_running = unrelated.try_wait().unwrap().is_none();
    let error = last_receipt_error(&core, &id);
    let _ = unrelated.kill();
    let _ = unrelated.wait();
    let _ = std::process::Command::new("taskkill")
        .args(["/PID", &real_pid.to_string(), "/T", "/F"])
        .status();

    assert!(still_running, "an unverified PID must not be terminated");
    assert!(error.contains("left running"), "{error}");
}

#[test]
fn recovery_terminates_the_recorded_process_when_identity_matches() {
    let (path, id, real_pid) = orphan_a_running_worker("pid-match");
    let core = Core::open(&path).unwrap();
    let error = last_receipt_error(&core, &id);
    // Clean up in case recovery did not.
    let _ = std::process::Command::new("taskkill")
        .args(["/PID", &real_pid.to_string(), "/T", "/F"])
        .status();
    assert!(
        error.contains("recorded process tree terminated"),
        "{error}"
    );
}

#[test]
fn large_output_written_just_before_exit_is_not_lost() {
    let bytes = 3_000_000usize;
    let spec = studio_core::execution::CommandSpec::new(
        "powershell.exe",
        vec![
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            format!("[Console]::Out.Write('x' * {bytes}); exit 0"),
        ],
    )
    .timeout_ms(60_000);
    let result = studio_core::execution::run(&spec);
    assert_eq!(result.exit_code, Some(0));
    assert!(!result.stdout_truncated);
    assert_eq!(
        result.stdout.len(),
        bytes,
        "output after exit must be drained"
    );
    assert!(result.error.is_none(), "{:?}", result.error);
}

#[test]
fn process_tree_lists_descendants_quickly() {
    // cmd starts ping as its child; the tree must contain both.
    let mut parent = std::process::Command::new("cmd")
        .args(["/C", "ping -n 30 127.0.0.1 >nul"])
        .spawn()
        .unwrap();
    let root = parent.id();
    let mut tree = Vec::new();
    let mut slowest = Duration::ZERO;
    for _ in 0..50 {
        let started = std::time::Instant::now();
        tree = studio_core::execution::list_tree(root);
        slowest = slowest.max(started.elapsed());
        if tree.len() >= 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = studio_core::execution::terminate_tree(root);
    let _ = parent.wait();

    assert_eq!(tree.first(), Some(&root), "root comes first: {tree:?}");
    assert!(tree.len() >= 2, "child process must be listed: {tree:?}");
    assert!(
        slowest < Duration::from_millis(500),
        "tree lookup took {slowest:?}; it must not spawn a shell"
    );
    assert!(
        studio_core::execution::list_tree(root).is_empty(),
        "an exited root has no tree"
    );
}

#[test]
fn running_worker_output_is_visible_before_it_finishes() {
    let path = temp_store("streaming");
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session("stream", temp_store("workspace").display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, "stream").unwrap();
    let spec = WorkerSpec::new(
        &turn.id,
        "two lines",
        "cmd",
        vec![
            "/C".into(),
            "echo line0& ping -n 4 127.0.0.1 >nul& echo line1".into(),
        ],
    );
    let id = core.submit_worker(&turn.id, spec).unwrap();

    let mut seen_early = None;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        core.pump().unwrap();
        let worker = core.workers().into_iter().find(|w| w.id == id).unwrap();
        if worker.stdout.contains("line0") {
            seen_early = Some(worker);
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let early = seen_early.expect("first line should be visible while the worker runs");
    assert_eq!(early.status, "running");
    assert!(!early.stdout.contains("line1"), "{:?}", early.stdout);

    assert!(core.wait_idle(Duration::from_secs(10)).unwrap());
    let worker = core.workers().into_iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.status, "succeeded");
    assert!(
        worker.stdout.starts_with(&early.stdout),
        "output only grows"
    );
    assert!(worker.stdout.contains("line1"));
}

/// cmd arguments that print `tick0` .. `tick{n-1}` about one second apart.
fn ticks(n: u32) -> Vec<String> {
    vec![
        "/C".into(),
        format!(
            "for /L %i in (0,1,{}) do @(echo tick%i& ping -n 2 127.0.0.1 >nul)",
            n - 1
        ),
    ]
}

/// Submit `spec`, wait until it runs, pause it for `pause_for`, resume it,
/// wait for it to finish, and return the finished worker.
fn run_with_pause(
    name: &str,
    spec_for: impl FnOnce(&str) -> WorkerSpec,
    pause_for: Duration,
) -> studio_core::model::Worker {
    let path = temp_store(name);
    let mut core = Core::open(&path).unwrap();
    let session = core
        .create_session(name, temp_store("workspace").display().to_string())
        .unwrap();
    let turn = core.create_turn(&session.id, name).unwrap();
    let id = core.submit_worker(&turn.id, spec_for(&turn.id)).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    loop {
        core.pump().unwrap();
        let w = core.workers().into_iter().find(|w| w.id == id).unwrap();
        if w.status == "running" && !w.stdout.is_empty() {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "worker should produce output before the pause"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    core.pause_worker(&id).unwrap();
    let paused_at = std::time::Instant::now();
    let stdout_of = |core: &mut Core| {
        core.pump().unwrap();
        core.workers()
            .into_iter()
            .find(|w| w.id == id)
            .unwrap()
            .stdout
    };
    // Let the suspend take effect, then require silence for the rest.
    std::thread::sleep(Duration::from_millis(300));
    let at_pause = stdout_of(&mut core);
    while paused_at.elapsed() < pause_for {
        core.pump().unwrap();
        std::thread::sleep(Duration::from_millis(100));
    }
    let at_resume = stdout_of(&mut core);
    assert_eq!(at_pause, at_resume, "worker produced output while paused");
    // Resuming must continue the same attempt. (If the worker had already
    // been killed, resume would start a new attempt instead.)
    assert_eq!(core.resume_worker(&id).unwrap(), "resumed");
    assert!(core.wait_idle(Duration::from_secs(30)).unwrap());
    let worker = core.workers().into_iter().find(|w| w.id == id).unwrap();
    assert_eq!(worker.attempts.len(), 1, "{:?}", worker.attempts);
    worker
}

#[test]
fn time_spent_paused_does_not_count_toward_the_wall_clock_budget() {
    // About 4 s of real work under a 7 s budget, paused for 8 s. cmd starts
    // in milliseconds, so start-up time on a slow runner does not eat the
    // budget.
    let worker = run_with_pause(
        "pause-budget",
        |turn| {
            let mut spec = WorkerSpec::new(turn, "short", "cmd", ticks(4));
            spec.timeout_ms = 7_000;
            spec
        },
        Duration::from_secs(8),
    );
    assert_eq!(worker.status, "succeeded", "{:?}", worker.last_error);
    assert!(!worker.timed_out);
    assert!(worker.stdout.contains("tick3"), "{:?}", worker.stdout);
}

#[test]
fn a_long_pause_is_not_mistaken_for_an_idle_worker() {
    // Prints about once a second (never idle while running) with a 3 s idle
    // limit, then is paused for 5 s.
    let worker = run_with_pause(
        "pause-idle",
        |turn| {
            let mut spec = WorkerSpec::new(turn, "chatty", "cmd", ticks(6));
            spec.idle_timeout_ms = 3_000;
            spec.timeout_ms = 30_000;
            spec
        },
        Duration::from_secs(5),
    );
    assert_eq!(worker.status, "succeeded", "{:?}", worker.last_error);
    assert!(!worker.idle_timeout);
    assert!(worker.stdout.contains("tick5"), "{:?}", worker.stdout);
}
