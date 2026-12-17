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
