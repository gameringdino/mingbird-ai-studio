use std::io::{self, Write};
use std::time::Duration;

fn usage() -> ! {
    eprintln!(
        "usage: studio-cli <init|new-session|new-turn|submit|wait|stop|pause|resume|retry|recover|recover-all|shutdown|list|follow> <store> [args...]"
    );
    std::process::exit(2);
}

fn follow_worker(core: &mut studio_core::Core, id: &str) -> Result<String, String> {
    let mut last_out = 0usize;
    let mut last_err = 0usize;
    loop {
        core.pump()?;
        let workers = core.workers();
        let worker = workers
            .iter()
            .find(|w| w.id == id)
            .ok_or("worker not found")?;
        if worker.stdout.len() > last_out {
            print!("{}", &worker.stdout[last_out..]);
            last_out = worker.stdout.len();
            io::stdout().flush().map_err(|e| e.to_string())?;
        }
        if worker.stderr.len() > last_err {
            print!("[stderr] {}", &worker.stderr[last_err..]);
            last_err = worker.stderr.len();
            io::stdout().flush().map_err(|e| e.to_string())?;
        }
        if matches!(
            worker.status.as_str(),
            "succeeded" | "failed" | "canceled" | "interrupted" | "stopped"
        ) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(String::new())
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
            let mut dep = None;
            let mut program_args = Vec::new();
            let mut follow = false;
            let mut index = 5usize;
            if args.len() == 6 {
                dep = args.get(5).cloned();
                index = 6;
            }
            while index < args.len() {
                match args[index].as_str() {
                    "--dep" => {
                        index += 1;
                        dep = args.get(index).cloned();
                    }
                    "--follow" => follow = true,
                    _ => program_args.push(args[index].clone()),
                }
                index += 1;
            }
            let mut spec = studio_core::model::WorkerSpec::new(turn, title, program, program_args);
            if let Some(dep) = dep {
                spec.depends_on = Some(dep);
            }
            let id = core.submit_worker(turn, spec)?;
            if follow {
                return follow_worker(&mut core, &id);
            }
            Ok(id)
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
        "pause" => core.pause_worker(&args[2]),
        "resume" | "retry" => core.resume_worker(&args[2]),
        "recover" => core.recover_session(&args[2]),
        "recover-all" => {
            let report = core.recover_all()?;
            Ok(format!(
                "recovered workers={} turns={} sessions={}",
                report.interrupted_workers, report.interrupted_turns, report.blocked_sessions
            ))
        }
        "shutdown" => core.shutdown(),
        "follow" => {
            let id = args.get(2).ok_or("worker id required")?;
            follow_worker(&mut core, id)
        }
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
