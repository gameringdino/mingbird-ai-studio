use std::io::{self, Write};
use std::time::Duration;

fn usage() -> ! {
    eprintln!(
        "usage: studio-cli <init|new-session|new-turn|submit|wait|stop|pause|resume|retry|recover|recover-all|shutdown|list|follow> <store> [args...]"
    );
    std::process::exit(2);
}

const TERMINAL: [&str; 5] = ["succeeded", "failed", "canceled", "interrupted", "stopped"];

/// Process exit code for a finished worker: 0 only when it succeeded; its own
/// non-zero exit code when it failed with one; otherwise 1.
fn worker_exit_code(worker: &studio_core::model::Worker) -> i32 {
    match worker.status.as_str() {
        "succeeded" => 0,
        "failed" => match worker.exit_code {
            Some(code) if code != 0 => code,
            _ => 1,
        },
        _ => 1,
    }
}

/// Keep this process attached to a worker until it reaches a terminal state.
///
/// A worker cannot outlive the CLI process that owns it: once this process
/// exits, the child is orphaned and the next `Core::open` must record it as
/// interrupted. So every command that starts a worker stays attached here.
/// With `stream`, output is printed as the core makes it available.
/// Returns a summary line and the exit code the CLI should report.
fn attach_worker(
    core: &mut studio_core::Core,
    id: &str,
    stream: bool,
) -> Result<(String, i32), String> {
    let mut last_out = 0usize;
    let mut last_err = 0usize;
    loop {
        core.pump()?;
        let workers = core.workers();
        let worker = workers
            .iter()
            .find(|w| w.id == id)
            .ok_or("worker not found")?;
        if stream {
            // The core only ever extends a running worker's output, so the
            // new part starts at the previous length. `get` keeps a
            // non-extending update (should one happen) from panicking.
            if let Some(new) = worker.stdout.get(last_out..).filter(|s| !s.is_empty()) {
                print!("{new}");
                last_out = worker.stdout.len();
                io::stdout().flush().map_err(|e| e.to_string())?;
            }
            if let Some(new) = worker.stderr.get(last_err..).filter(|s| !s.is_empty()) {
                eprint!("{new}");
                last_err = worker.stderr.len();
                io::stderr().flush().map_err(|e| e.to_string())?;
            }
        }
        if TERMINAL.contains(&worker.status.as_str()) {
            let code = worker_exit_code(worker);
            let exit = worker
                .exit_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "none".into());
            return Ok((format!("{id}\t{}\texit={exit}", worker.status), code));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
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
    let mut exit_code = 0i32;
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
            // Legacy form: a single extra positional argument is a dependency
            // id. A flag in that position is still a flag.
            if args.len() == 6 && !args[5].starts_with("--") {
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
            // Print the id before attaching so it is visible while the worker
            // runs.
            println!("{id}");
            io::stdout().flush().map_err(|e| e.to_string())?;
            let (summary, code) = attach_worker(&mut core, &id, follow)?;
            exit_code = code;
            Ok(summary)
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
        "resume" | "retry" => {
            let id = args.get(2).ok_or("worker id required")?;
            let message = core.resume_worker(id)?;
            println!("{message}");
            let (summary, code) = attach_worker(&mut core, id, false)?;
            exit_code = code;
            Ok(summary)
        }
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
            let (summary, code) = attach_worker(&mut core, id, true)?;
            exit_code = code;
            Ok(summary)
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
    // Release the store lock before exiting: std::process::exit skips
    // destructors.
    drop(core);
    match result {
        Ok(text) => {
            println!("{text}");
            std::process::exit(exit_code);
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}
