use std::time::Duration;

slint::include_modules!();

fn refresh(path: &str, app: &App) {
    match studio_core::Core::open(path) {
        Ok(core) => {
            let sessions = core
                .sessions()
                .iter()
                .map(|s| format!("• {} [{}] — {}", s.title, s.status, s.workspace))
                .collect::<Vec<_>>()
                .join("\n");
            let workers = core
                .workers()
                .iter()
                .map(|w| {
                    format!(
                        "• {} [{}] attempt {} exit {:?}",
                        w.title, w.status, w.attempt, w.exit_code
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            app.set_sessions(if sessions.is_empty() {
                "No sessions loaded.".into()
            } else {
                sessions.into()
            });
            app.set_workers(if workers.is_empty() {
                "No workers loaded.".into()
            } else {
                workers.into()
            });
        }
        Err(e) => {
            app.set_sessions(format!("Could not open store: {e}").into());
            app.set_workers(String::new().into());
        }
    }
}

fn run_smoke(path: &str, app: &App) {
    let mut core = match studio_core::Core::open(path) {
        Ok(c) => c,
        Err(e) => {
            app.set_sessions(format!("Could not open store: {e}").into());
            return;
        }
    };
    let session = match core.create_session("Native smoke", ".") {
        Ok(s) => s,
        Err(e) => {
            app.set_sessions(format!("Could not create session: {e}").into());
            return;
        }
    };
    let turn = match core.create_turn(&session.id, "native worker smoke") {
        Ok(t) => t,
        Err(e) => {
            app.set_sessions(format!("Could not create turn: {e}").into());
            return;
        }
    };

    let first_id = core
        .submit_worker(
            &turn.id,
            studio_core::model::WorkerSpec::new(
                &turn.id,
                "echo",
                "cmd",
                vec!["/C".into(), "echo native-ok".into()],
            ),
        )
        .unwrap();
    let mut second = studio_core::model::WorkerSpec::new(
        &turn.id,
        "dependent",
        "cmd",
        vec!["/C".into(), "echo dependent-ok".into()],
    );
    second.depends_on = Some(first_id);
    let _ = core.submit_worker(&turn.id, second);

    let mut third = studio_core::model::WorkerSpec::new(
        &turn.id,
        "parallel",
        "cmd",
        vec!["/C".into(), "echo parallel-ok".into()],
    );
    third.timeout_ms = 5_000;
    let _ = core.submit_worker(&turn.id, third);

    if let Ok(true) = core.wait_idle(Duration::from_secs(10)) {
        refresh(path, app);
        println!(
            "native smoke complete: session={} turn={}",
            session.id, turn.id
        );
    } else {
        app.set_sessions("Native smoke timed out; inspect the store.".into());
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    let path = std::sync::Arc::new(
        std::env::var("STUDIO_STORE").unwrap_or_else(|_| "state/native-ui.json".into()),
    );

    let run_path = path.clone();
    let run_weak = app.as_weak();
    app.on_run_requested(move || {
        if let Some(app) = run_weak.upgrade() {
            run_smoke(&run_path, &app);
        }
    });

    let refresh_path = path.clone();
    let refresh_weak = app.as_weak();
    app.on_refresh_requested(move || {
        if let Some(app) = refresh_weak.upgrade() {
            refresh(&refresh_path, &app);
        }
    });

    refresh(path.as_str(), &app);
    app.window().show()?;
    slint::run_event_loop()?;
    Ok(())
}
