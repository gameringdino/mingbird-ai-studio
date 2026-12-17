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
    std::thread::sleep(Duration::from_millis(500));
    let pid = core
        .workers()
        .iter()
        .find(|w| w.id == id)
        .and_then(|w| w.pid)
        .expect("running worker should expose its pid");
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
    let session_id = {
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
        std::thread::sleep(Duration::from_millis(500));
        let pid = core
            .workers()
            .iter()
            .find(|w| w.id == id)
            .and_then(|w| w.pid)
            .expect("running worker should expose its pid");
        let status = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status()
            .unwrap();
        assert!(status.success());
        session.id
    };
    // Dropping Core simulates an app restart; the child was killed but the
    // persisted worker still says running until the new process reconciles it.
    let mut core = Core::open(&path).unwrap();
    let msg = core.recover_session(&session_id).unwrap();
    assert!(msg.contains("no replay"), "{msg}");
    let workers = core.workers();
    let worker = workers.iter().find(|w| w.status == "interrupted").unwrap();
    assert!(
        worker
            .attempts
            .last()
            .and_then(|r| r.error.as_ref())
            .map(|e| e.contains("stale worker"))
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
        "failed"
    );
}
