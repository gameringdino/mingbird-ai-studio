use std::{
    io::Read,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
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
    pub max_output_bytes: u64,
    pub idle_timeout_ms: u64,
    pub repetition_threshold: usize,
}

impl CommandSpec {
    pub fn new(program: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            program: program.into(),
            args,
            cwd: None,
            timeout_ms: 30_000,
            max_output_bytes: 8 * 1024 * 1024,
            idle_timeout_ms: 0,
            repetition_threshold: 50,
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

    pub fn max_output_bytes(mut self, bytes: u64) -> Self {
        self.max_output_bytes = bytes;
        self
    }

    pub fn idle_timeout_ms(mut self, ms: u64) -> Self {
        self.idle_timeout_ms = ms;
        self
    }

    pub fn repetition_threshold(mut self, threshold: usize) -> Self {
        self.repetition_threshold = threshold;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ExecutionResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub idle_timeout: bool,
    pub canceled: bool,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    pub repetition_detected: bool,
    pub repetition_detail: String,
    pub error: Option<String>,
    pub pid: u32,
    pub terminated_tree: Vec<u32>,
}

struct Progress {
    total_bytes: AtomicU64,
    last_activity_ms: AtomicU64,
}

impl Progress {
    fn new() -> Self {
        Self {
            total_bytes: AtomicU64::new(0),
            last_activity_ms: AtomicU64::new(now_ms()),
        }
    }

    fn record(&self, bytes: u64) {
        self.total_bytes.fetch_add(bytes, Ordering::Relaxed);
        self.last_activity_ms.store(now_ms(), Ordering::Relaxed);
    }

    fn idle_for(&self) -> Duration {
        let last = self.last_activity_ms.load(Ordering::Relaxed);
        Duration::from_millis(now_ms().saturating_sub(last))
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

struct OutputBuffer {
    stdout: Mutex<Vec<u8>>,
    stderr: Mutex<Vec<u8>>,
    stdout_truncated: AtomicBool,
    stderr_truncated: AtomicBool,
}

impl OutputBuffer {
    fn new() -> Self {
        Self {
            stdout: Mutex::new(Vec::new()),
            stderr: Mutex::new(Vec::new()),
            stdout_truncated: AtomicBool::new(false),
            stderr_truncated: AtomicBool::new(false),
        }
    }

    fn take(&self) -> (String, bool, String, bool) {
        (
            String::from_utf8_lossy(&self.stdout.lock().unwrap()).into_owned(),
            self.stdout_truncated.load(Ordering::Relaxed),
            String::from_utf8_lossy(&self.stderr.lock().unwrap()).into_owned(),
            self.stderr_truncated.load(Ordering::Relaxed),
        )
    }
}

fn read_bounded(
    mut stream: impl Read + Send + 'static,
    cap: u64,
    progress: Arc<Progress>,
    sink: Arc<OutputBuffer>,
    stdout: bool,
) {
    let buf = if stdout { &sink.stdout } else { &sink.stderr };
    let truncated = if stdout {
        &sink.stdout_truncated
    } else {
        &sink.stderr_truncated
    };
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                progress.record(n as u64);
                let remaining = cap.saturating_sub(buf.lock().unwrap().len() as u64);
                if remaining == 0 {
                    truncated.store(true, Ordering::Relaxed);
                } else {
                    let take = (n as u64).min(remaining) as usize;
                    buf.lock().unwrap().extend_from_slice(&chunk[..take]);
                    if take < n {
                        truncated.store(true, Ordering::Relaxed);
                    }
                }
            }
            Err(_) => break,
        }
    }
}

fn detect_repetition(stdout: &str, stderr: &str, threshold: usize) -> Option<String> {
    if threshold == 0 {
        return None;
    }
    for text in [stdout, stderr] {
        let mut last: Option<&str> = None;
        let mut run = 0usize;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                last = None;
                run = 0;
                continue;
            }
            if Some(trimmed) == last {
                run += 1;
                if run >= threshold {
                    return Some(format!("{run} consecutive repetitions of {trimmed:?}"));
                }
            } else {
                last = Some(trimmed);
                run = 1;
            }
        }
    }
    None
}

#[cfg(windows)]
fn list_tree(root: u32) -> Vec<u32> {
    let script = format!(
        "$root={root}; $ids=New-Object System.Collections.Generic.List[uint32]; $q=New-Object System.Collections.Generic.Queue[uint32]; $q.Enqueue($root); $ids.Add($root); while ($q.Count -gt 0) {{ $p=$q.Dequeue(); Get-CimInstance Win32_Process -Filter \"ParentProcessId=$p\" | ForEach-Object {{ $ids.Add($_.ProcessId); $q.Enqueue($_.ProcessId) }} }}; $ids -join ','"
    );
    let Ok(output) = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .split(',')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .collect()
}

#[cfg(windows)]
pub fn terminate_tree(root: u32) -> std::io::Result<()> {
    let pid = root.to_string();
    let status = Command::new("taskkill")
        .args(["/PID", pid.as_str(), "/T", "/F"])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("taskkill exited with {}", status.code().unwrap_or(-1)),
        ))
    }
}

#[cfg(unix)]
fn list_tree(_root: u32) -> Vec<u32> {
    Vec::new()
}

#[cfg(unix)]
pub fn terminate_tree(root: u32) -> std::io::Result<()> {
    let pid = root.to_string();
    let status = Command::new("kill").arg(pid).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("kill exited with {}", status.code().unwrap_or(-1)),
        ))
    }
}

fn stop_tree(slot: &Arc<Mutex<Option<Child>>>, root: u32, tree: &mut Vec<u32>) {
    if tree.is_empty() {
        *tree = list_tree(root);
    }
    let _ = terminate_tree(root);
    let mut guard = slot.lock().unwrap();
    if let Some(child) = guard.as_mut() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn make_result(
    pid: u32,
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
    idle_timeout: bool,
    canceled: bool,
    stdout_truncated: bool,
    stderr_truncated: bool,
    repetition: Option<String>,
    error: Option<String>,
    tree: Vec<u32>,
) -> ExecutionResult {
    ExecutionResult {
        exit_code,
        stdout,
        stderr,
        timed_out,
        idle_timeout,
        canceled,
        stdout_truncated,
        stderr_truncated,
        repetition_detected: repetition.is_some(),
        repetition_detail: repetition.unwrap_or_default(),
        error,
        pid,
        terminated_tree: tree,
    }
}

fn finish(
    pid: u32,
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
    idle_timeout: bool,
    canceled: bool,
    stdout_truncated: bool,
    stderr_truncated: bool,
    repetition_threshold: usize,
    error: Option<String>,
    tree: Vec<u32>,
) -> ExecutionResult {
    let repetition = detect_repetition(&stdout, &stderr, repetition_threshold);
    make_result(
        pid,
        exit_code,
        stdout,
        stderr,
        timed_out,
        idle_timeout,
        canceled,
        stdout_truncated,
        stderr_truncated,
        repetition,
        error,
        tree,
    )
}

pub fn run_with_control(
    spec: &CommandSpec,
    cancel: Arc<AtomicBool>,
    slot: Arc<Mutex<Option<Child>>>,
    pid_slot: &Arc<Mutex<Option<u32>>>,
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
            return make_result(
                0,
                None,
                String::new(),
                format!("spawn failed: {e}"),
                false,
                false,
                false,
                false,
                false,
                None,
                Some(format!("spawn failed: {e}")),
                Vec::new(),
            )
        }
    };
    let pid = child.id();
    *pid_slot.lock().unwrap() = Some(pid);
    *slot.lock().unwrap() = Some(child);
    let (out, err) = {
        let mut guard = slot.lock().unwrap();
        let child = guard.as_mut().expect("child slot");
        (
            child.stdout.take().expect("stdout"),
            child.stderr.take().expect("stderr"),
        )
    };
    let progress = Arc::new(Progress::new());
    let output = Arc::new(OutputBuffer::new());
    let cap = spec.max_output_bytes;
    let out_progress = progress.clone();
    let err_progress = progress.clone();
    let out_sink = output.clone();
    let err_sink = output.clone();
    // Reader threads are intentionally detached: after a tree kill, an orphan
    // holding the pipe must not be able to block termination or result 수거.
    let _out_thread = thread::spawn(move || read_bounded(out, cap, out_progress, out_sink, true));
    let _err_thread = thread::spawn(move || read_bounded(err, cap, err_progress, err_sink, false));

    let start = Instant::now();
    let idle_timeout = Duration::from_millis(spec.idle_timeout_ms);
    let timeout = Duration::from_millis(spec.timeout_ms);
    let mut tree: Vec<u32> = Vec::new();

    let status = loop {
        if cancel.load(Ordering::SeqCst) {
            stop_tree(&slot, pid, &mut tree);
            thread::sleep(Duration::from_millis(50));
            let (stdout, stdout_truncated, stderr, stderr_truncated) = output.take();
            return finish(
                pid,
                None,
                stdout,
                stderr,
                false,
                false,
                true,
                stdout_truncated,
                stderr_truncated,
                spec.repetition_threshold,
                Some("canceled by worker control".into()),
                tree,
            );
        }

        let mut action: Option<&str> = None;
        let mut wait_error: Option<String> = None;
        {
            let mut guard = slot.lock().unwrap();
            let child = guard.as_mut().expect("child slot");
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {
                    if start.elapsed() >= timeout {
                        action = Some("timeout");
                    } else if idle_timeout > Duration::ZERO && progress.idle_for() >= idle_timeout {
                        action = Some("idle");
                    }
                }
                Err(e) => {
                    action = Some("error");
                    wait_error = Some(format!("process wait failed: {e}"));
                }
            }
        }

        match action {
            Some("timeout") => {
                stop_tree(&slot, pid, &mut tree);
                thread::sleep(Duration::from_millis(50));
                let (stdout, stdout_truncated, stderr, stderr_truncated) = output.take();
                return finish(
                    pid,
                    None,
                    stdout,
                    stderr,
                    true,
                    false,
                    false,
                    stdout_truncated,
                    stderr_truncated,
                    spec.repetition_threshold,
                    Some(format!(
                        "execution exceeded the {timeout:?} budget; process tree terminated"
                    )),
                    tree,
                );
            }
            Some("idle") => {
                stop_tree(&slot, pid, &mut tree);
                thread::sleep(Duration::from_millis(50));
                let (stdout, stdout_truncated, stderr, stderr_truncated) = output.take();
                return finish(
                    pid,
                    None,
                    stdout,
                    stderr,
                    false,
                    true,
                    false,
                    stdout_truncated,
                    stderr_truncated,
                    spec.repetition_threshold,
                    Some(format!(
                        "no output for {idle_timeout:?}; process tree terminated"
                    )),
                    tree,
                );
            }
            Some("error") => {
                stop_tree(&slot, pid, &mut tree);
                thread::sleep(Duration::from_millis(50));
                let (stdout, stdout_truncated, stderr, stderr_truncated) = output.take();
                return finish(
                    pid,
                    None,
                    stdout,
                    stderr,
                    false,
                    false,
                    false,
                    stdout_truncated,
                    stderr_truncated,
                    spec.repetition_threshold,
                    wait_error,
                    tree,
                );
            }
            _ => thread::sleep(Duration::from_millis(25)),
        }
    };

    thread::sleep(Duration::from_millis(25));
    let (stdout, stdout_truncated, stderr, stderr_truncated) = output.take();
    finish(
        pid,
        status.code(),
        stdout,
        stderr,
        false,
        false,
        false,
        stdout_truncated,
        stderr_truncated,
        spec.repetition_threshold,
        None,
        tree,
    )
}

pub fn run(spec: &CommandSpec) -> ExecutionResult {
    let cancel = Arc::new(AtomicBool::new(false));
    let slot = Arc::new(Mutex::new(None));
    let pid_slot = Arc::new(Mutex::new(None));
    run_with_control(spec, cancel, slot, &pid_slot)
}
