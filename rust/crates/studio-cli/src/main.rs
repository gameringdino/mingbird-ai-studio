use std::time::Duration;

fn usage() -> ! {
    eprintln!(
        "usage: studio-cli <init|new-session|new-turn|submit|wait|stop|resume|retry|recover|list> <store> [args...]"
    );
    std::process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
    }
    let command = args[0].as_str();
    let store = args[1].clone();
    let mut core = match studio_core::Core::open(&store) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("open failed: {e}");
            std::process::exit(1);
        }
    };
    let result: Result<String, String> = (|| match command {
        "new-session" => {
            let title = args.get(2).cloned().unwrap_or_else(|| "session".into());
            let workspace = args.get(3).cloned().unwrap_or_default();
            let s = core.create_session(title, workspace)?;
            Ok(format!("{}\t{}", s.id, s.title))
        }
        "new-turn" => {
            let session = args.get(2).ok_or("session id required")?;
            let prompt = args.get(3).cloned().unwrap_or_default();
            let t = core.create_turn(session, prompt)?;
            Ok(t.id)
        }
        "submit" => {
            let turn = args.get(2).ok_or("turn id required")?;
            let title = args.get(3).cloned().unwrap_or_else(|| "worker".into());
            let program = args.get(4).cloned().unwrap_or_else(|| "cmd".into());
            let dep = args.get(5).map(|s| s.to_string());
            let mut spec = studio_core::model::WorkerSpec::new(turn, title, program, Vec::new());
            if let Some(dep) = dep {
                spec.depends_on = Some(dep);
            }
            core.submit_worker(turn, spec)
        }
        "pump" => {
            core.pump()?;
            Ok("pumped".into())
        }
        "wait" => {
            let ok = core.wait_idle(Duration::from_secs(30))?;
            if ok {
                Ok("idle".into())
            } else {
                Err("timeout waiting for workers".into())
            }
        }
        "stop" => core.stop_worker(&args[2]),
        "resume" | "retry" => core.resume_worker(&args[2]),
        "recover" => core.recover_session(&args[2]),
        "list" => {
            let data = core.snapshot_for_cli();
            Ok(format!(
                "sessions={}\nturns={}\nworkers={}",
                data.sessions.len(),
                data.turns.len(),
                data.workers.len()
            ))
        }
        _ => usage(),
    })();
    match result {
        Ok(text) => println!("{text}"),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}
