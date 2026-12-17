use std::{
    io::Read,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub timeout_ms: u64,
}

impl CommandSpec {
    pub fn new(program: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            program: program.into(),
            args,
            cwd: None,
            timeout_ms: 30_000,
        }
    }
    pub fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }
    pub fn cwd(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct ExecutionResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub canceled: bool,
}

pub fn run_with_control(
    spec: &CommandSpec,
    cancel: Arc<AtomicBool>,
    slot: Arc<Mutex<Option<Child>>>,
) -> ExecutionResult {
    let mut cmd = Command::new(&spec.program);
    cmd.args(&spec.args);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(cwd) = &spec.cwd {
        cmd.current_dir(cwd);
    }
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return ExecutionResult {
                exit_code: None,
                stdout: String::new(),
                stderr: format!("spawn failed: {e}"),
                timed_out: false,
                canceled: false,
            }
        }
    };
    *slot.lock().unwrap() = Some(child);
    let (mut out, mut err) = {
        let mut guard = slot.lock().unwrap();
        let child = guard.as_mut().expect("child slot");
        (
            child.stdout.take().expect("stdout"),
            child.stderr.take().expect("stderr"),
        )
    };
    let out_thread = thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        s
    });
    let err_thread = thread::spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });
    let start = Instant::now();
    let timeout = Duration::from_millis(spec.timeout_ms);
    let status = loop {
        if cancel.load(Ordering::SeqCst) {
            let mut guard = slot.lock().unwrap();
            let child = guard.as_mut().expect("child slot");
            let _ = child.kill();
            let _ = child.wait();
            return ExecutionResult {
                exit_code: None,
                stdout: out_thread.join().unwrap_or_default(),
                stderr: err_thread.join().unwrap_or_default(),
                timed_out: false,
                canceled: true,
            };
        }
        let mut guard = slot.lock().unwrap();
        let child = guard.as_mut().expect("child slot");
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return ExecutionResult {
                        exit_code: None,
                        stdout: out_thread.join().unwrap_or_default(),
                        stderr: err_thread.join().unwrap_or_default(),
                        timed_out: true,
                        canceled: false,
                    };
                }
                drop(guard);
                thread::sleep(Duration::from_millis(25));
            }
            Err(e) => {
                return ExecutionResult {
                    exit_code: None,
                    stdout: String::new(),
                    stderr: format!("wait failed: {e}"),
                    timed_out: false,
                    canceled: false,
                }
            }
        }
    };
    ExecutionResult {
        exit_code: status.code(),
        stdout: out_thread.join().unwrap_or_default(),
        stderr: err_thread.join().unwrap_or_default(),
        timed_out: false,
        canceled: false,
    }
}

pub fn run(spec: &CommandSpec) -> ExecutionResult {
    let cancel = Arc::new(AtomicBool::new(false));
    let slot = Arc::new(Mutex::new(None));
    run_with_control(spec, cancel, slot)
}
