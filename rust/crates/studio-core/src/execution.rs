use crate::security::WorkspacePolicy;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc, Mutex,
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
    pub workspace: Option<PathBuf>,
    pub allowed_roots: Vec<PathBuf>,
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
            workspace: None,
            allowed_roots: Vec::new(),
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

    pub fn workspace(mut self, root: impl Into<PathBuf>) -> Self {
        self.workspace = Some(root.into());
        self
    }

    pub fn allowed_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.allowed_roots.push(root.into());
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
    /// Creation time of `pid`, captured while this process still held the
    /// child's handle. `None` when it could not be read.
    pub pid_started: Option<u64>,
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

    /// Restart the idle clock, e.g. after a pause, so time spent suspended
    /// is not counted as silence.
    fn touch(&self) {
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

/// Output captured from a running process. Shared with the caller so it can
/// read output while the process is still running.
pub struct OutputBuffer {
    stdout: Mutex<Vec<u8>>,
    stderr: Mutex<Vec<u8>>,
    stdout_truncated: AtomicBool,
    stderr_truncated: AtomicBool,
}

impl Default for OutputBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Decode `bytes`, leaving out an incomplete UTF-8 sequence at the very end
/// (the rest of it has not been read yet). Successive calls on a growing
/// buffer therefore return strings that only ever extend each other.
fn complete_prefix(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(error) if error.error_len().is_none() => {
            String::from_utf8_lossy(&bytes[..error.valid_up_to()]).into_owned()
        }
        Err(_) => {
            // An invalid sequence somewhere: decode lossily, but still keep
            // back a trailing incomplete sequence.
            let mut end = bytes.len();
            for back in 1..=3.min(bytes.len()) {
                let candidate = bytes.len() - back;
                if let Err(e) = std::str::from_utf8(&bytes[candidate..]) {
                    if e.error_len().is_none() && e.valid_up_to() == 0 {
                        end = candidate;
                        break;
                    }
                }
            }
            String::from_utf8_lossy(&bytes[..end]).into_owned()
        }
    }
}

impl OutputBuffer {
    pub fn new() -> Self {
        Self {
            stdout: Mutex::new(Vec::new()),
            stderr: Mutex::new(Vec::new()),
            stdout_truncated: AtomicBool::new(false),
            stderr_truncated: AtomicBool::new(false),
        }
    }

    /// Bytes captured so far on (stdout, stderr).
    pub fn lens(&self) -> (usize, usize) {
        (
            self.stdout.lock().unwrap().len(),
            self.stderr.lock().unwrap().len(),
        )
    }

    /// Output captured so far as (stdout, stderr), without a trailing
    /// incomplete UTF-8 sequence.
    pub fn snapshot(&self) -> (String, String) {
        (
            complete_prefix(&self.stdout.lock().unwrap()),
            complete_prefix(&self.stderr.lock().unwrap()),
        )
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
mod process_snapshot {
    use std::os::windows::raw::HANDLE;

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
    const MAX_PATH: usize = 260;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; MAX_PATH],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, process_id: u32) -> HANDLE;
        fn Process32FirstW(snapshot: HANDLE, entry: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snapshot: HANDLE, entry: *mut ProcessEntry32W) -> i32;
        fn CloseHandle(handle: HANDLE) -> i32;
    }

    /// (pid, parent pid) for every process in one consistent snapshot.
    pub fn processes() -> Vec<(u32, u32)> {
        // SAFETY: plain FFI call; the returned handle is checked and closed
        // below on every path.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return Vec::new();
        }
        let mut entry = ProcessEntry32W {
            dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0; MAX_PATH],
        };
        let mut out = Vec::new();
        // SAFETY: `snapshot` is a valid snapshot handle and `entry` is a
        // correctly sized PROCESSENTRY32W with dw_size set, as the API requires.
        let mut ok = unsafe { Process32FirstW(snapshot, &mut entry) };
        while ok != 0 {
            out.push((entry.th32_process_id, entry.th32_parent_process_id));
            // SAFETY: as above.
            ok = unsafe { Process32NextW(snapshot, &mut entry) };
        }
        // SAFETY: `snapshot` was returned by CreateToolhelp32Snapshot and is
        // closed exactly once.
        unsafe { CloseHandle(snapshot) };
        out
    }
}

/// The root process and all of its descendants, root first.
///
/// Uses one native process snapshot (milliseconds) instead of spawning a
/// shell. A process only counts as a child when it started no earlier than
/// its parent: Windows does not clear a parent PID when the parent exits, so
/// an old process whose parent PID was later reused by `root` (or by one of
/// its descendants) must not be treated as part of the tree.
#[cfg(windows)]
pub fn list_tree(root: u32) -> Vec<u32> {
    let all = process_snapshot::processes();
    if !all.iter().any(|(pid, _)| *pid == root) {
        return Vec::new();
    }
    let mut tree = vec![root];
    let mut index = 0;
    while index < tree.len() {
        let parent = tree[index];
        let parent_started = crate::store::process_start_time(parent);
        for (pid, ppid) in &all {
            if *ppid != parent || *pid == parent || tree.contains(pid) {
                continue;
            }
            let child_started = crate::store::process_start_time(*pid);
            let newer = match (parent_started, child_started) {
                (Some(p), Some(c)) => c >= p,
                // Cannot prove the relationship either way; include it so
                // a real child is not left running.
                _ => true,
            };
            if newer {
                tree.push(*pid);
            }
        }
        index += 1;
    }
    tree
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
        Err(std::io::Error::other(format!(
            "taskkill exited with {}",
            status.code().unwrap_or(-1)
        )))
    }
}

#[cfg(windows)]
mod process_control {
    use std::io;
    use std::os::windows::raw::HANDLE;

    const PROCESS_SUSPEND_RESUME: u32 = 0x0800;
    const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> HANDLE;
        fn CloseHandle(hObject: HANDLE) -> i32;
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn NtSuspendProcess(processHandle: HANDLE) -> i32;
        fn NtResumeProcess(processHandle: HANDLE) -> i32;
    }

    pub fn control_tree(root: u32, suspend: bool) -> io::Result<Vec<u32>> {
        let tree = super::list_tree(root);
        let mut failures = 0usize;
        for pid in &tree {
            // SAFETY: the handle is opened with process-suspend access and
            // closed on every path; the PID is validated by OpenProcess.
            let handle = unsafe { OpenProcess(PROCESS_SUSPEND_RESUME, 0, *pid) };
            if handle == INVALID_HANDLE_VALUE || handle.is_null() {
                failures += 1;
                continue;
            }
            // SAFETY: handle is a valid process handle from OpenProcess and
            // remains open until CloseHandle below.
            let status = unsafe {
                if suspend {
                    NtSuspendProcess(handle)
                } else {
                    NtResumeProcess(handle)
                }
            };
            // SAFETY: handle is valid and owned by this call.
            let closed = unsafe { CloseHandle(handle) };
            if status != 0 || closed == 0 {
                failures += 1;
            }
        }
        let action = if suspend { "suspend" } else { "resume" };
        if failures == tree.len() {
            Err(io::Error::other(format!(
                "could not {action} process tree {root}"
            )))
        } else {
            Ok(tree)
        }
    }
}

#[cfg(windows)]
pub fn suspend_tree(root: u32) -> std::io::Result<Vec<u32>> {
    process_control::control_tree(root, true)
}

#[cfg(windows)]
pub fn resume_tree(root: u32) -> std::io::Result<Vec<u32>> {
    process_control::control_tree(root, false)
}

#[cfg(unix)]
pub fn list_tree(root: u32) -> Vec<u32> {
    vec![root]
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

#[cfg(unix)]
pub fn suspend_tree(root: u32) -> std::io::Result<Vec<u32>> {
    let status = Command::new("kill")
        .args(["-STOP", &format!("-{root}")])
        .status()?;
    if status.success() {
        Ok(vec![root])
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("kill -STOP exited with {}", status.code().unwrap_or(-1)),
        ))
    }
}

#[cfg(unix)]
pub fn resume_tree(root: u32) -> std::io::Result<Vec<u32>> {
    let status = Command::new("kill")
        .args(["-CONT", &format!("-{root}")])
        .status()?;
    if status.success() {
        Ok(vec![root])
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("kill -CONT exited with {}", status.code().unwrap_or(-1)),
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

#[allow(clippy::too_many_arguments)]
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
        pid_started: None,
        terminated_tree: tree,
    }
}

#[allow(clippy::too_many_arguments)]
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
    pid_started: Option<u64>,
    drained: bool,
) -> ExecutionResult {
    let repetition = detect_repetition(&stdout, &stderr, repetition_threshold);
    let error = if drained {
        error
    } else {
        let note = "output may be incomplete: a descendant process still held the output pipe";
        Some(match error {
            Some(error) => format!("{error}; {note}"),
            None => note.to_string(),
        })
    };
    let mut result = make_result(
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
    );
    result.pid_started = pid_started;
    result
}

/// Wait for both output readers to reach end-of-stream. The readers stay
/// detached so a descendant that keeps the pipe open cannot block forever,
/// but a normal exit must not lose output that is still in the pipe.
fn wait_readers(readers: &[thread::JoinHandle<()>], limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if readers.iter().all(|r| r.is_finished()) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(5));
    }
}

/// How long to wait for the readers after the process exited by itself.
const DRAIN_AFTER_EXIT: Duration = Duration::from_secs(2);
/// How long to wait for the readers after the process tree was terminated.
const DRAIN_AFTER_KILL: Duration = Duration::from_millis(500);

fn prepare_command(spec: &CommandSpec) -> Result<Command, String> {
    let mut cmd = Command::new(&spec.program);
    cmd.args(&spec.args);
    let cwd: Option<PathBuf> = if let Some(root) = &spec.workspace {
        let policy = WorkspacePolicy::new(root.clone())
            .map_err(|e| format!("workspace authorization: {e}"))?;
        match &spec.cwd {
            Some(cwd) => Some(policy.validate_existing(Path::new(cwd))?),
            None => Some(policy.validate_existing(root)?),
        }
    } else if !spec.allowed_roots.is_empty() {
        let policy = WorkspacePolicy::with_roots(spec.allowed_roots.iter().cloned())
            .map_err(|e| format!("workspace authorization: {e}"))?;
        let cwd = spec
            .cwd
            .as_deref()
            .ok_or("workspace authorization requires a working directory")?;
        Some(policy.validate_existing(Path::new(cwd))?)
    } else {
        spec.cwd.clone()
    };
    if let Some(cwd) = cwd {
        cmd.current_dir(cwd);
    }
    Ok(cmd)
}

pub fn run_with_control(
    spec: &CommandSpec,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    slot: Arc<Mutex<Option<Child>>>,
    pid_slot: &Arc<Mutex<Option<u32>>>,
    input: Option<mpsc::Receiver<Vec<u8>>>,
    output: Arc<OutputBuffer>,
) -> ExecutionResult {
    let mut cmd = match prepare_command(spec) {
        Ok(cmd) => cmd,
        Err(error) => {
            return make_result(
                0,
                None,
                String::new(),
                String::new(),
                false,
                false,
                false,
                false,
                false,
                None,
                Some(error),
                Vec::new(),
            )
        }
    };
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if input.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = match cmd.spawn() {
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
    // Read while `child` still owns a handle to the process, so the PID
    // cannot have been reused yet.
    let pid_started = crate::store::process_start_time(pid);
    *pid_slot.lock().unwrap() = Some(pid);
    if let Some(input_rx) = input {
        let stdin = child.stdin.take().expect("stdin");
        // The writer lives as long as the sender (the Manager's shared handle)
        // or until the child exits and writes fail. Input is streamed without
        // buffering the whole worker lifetime.
        let _stdin_thread = thread::spawn(move || {
            let mut stdin = stdin;
            while let Ok(bytes) = input_rx.recv() {
                if stdin.write_all(&bytes).is_err() {
                    break;
                }
            }
        });
    }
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
    let cap = spec.max_output_bytes;
    let out_progress = progress.clone();
    let err_progress = progress.clone();
    let out_sink = output.clone();
    let err_sink = output.clone();
    // Reader threads are intentionally detached: after a tree kill, an orphan
    // holding the pipe must not be able to block termination or result collection.
    let readers = [
        thread::spawn(move || read_bounded(out, cap, out_progress, out_sink, true)),
        thread::spawn(move || read_bounded(err, cap, err_progress, err_sink, false)),
    ];

    let start = Instant::now();
    let idle_timeout = Duration::from_millis(spec.idle_timeout_ms);
    let timeout = Duration::from_millis(spec.timeout_ms);
    let mut tree: Vec<u32> = Vec::new();
    let mut paused = false;
    // Time spent suspended does not count toward the wall-clock budget:
    // the budget limits how long the worker runs, not how long the
    // operator keeps it paused.
    let mut paused_total = Duration::ZERO;
    let mut paused_since: Option<Instant> = None;

    let status = loop {
        if cancel.load(Ordering::SeqCst) {
            stop_tree(&slot, pid, &mut tree);
            let drained = wait_readers(&readers, DRAIN_AFTER_KILL);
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
                pid_started,
                drained,
            );
        }

        if pause.load(Ordering::SeqCst) {
            if !paused && suspend_tree(pid).is_ok() {
                paused = true;
                paused_since = Some(Instant::now());
            }
        } else if paused {
            let _ = resume_tree(pid);
            paused = false;
            if let Some(since) = paused_since.take() {
                paused_total += since.elapsed();
            }
            progress.touch();
        }
        let active = start.elapsed().saturating_sub(paused_total).saturating_sub(
            paused_since
                .map(|since| since.elapsed())
                .unwrap_or_default(),
        );

        let mut action: Option<&str> = None;
        let mut wait_error: Option<String> = None;
        {
            let mut guard = slot.lock().unwrap();
            let child = guard.as_mut().expect("child slot");
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {
                    if active >= timeout {
                        action = Some("timeout");
                    } else if !paused
                        && idle_timeout > Duration::ZERO
                        && progress.idle_for() >= idle_timeout
                    {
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
                let drained = wait_readers(&readers, DRAIN_AFTER_KILL);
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
                    pid_started,
                    drained,
                );
            }
            Some("idle") => {
                stop_tree(&slot, pid, &mut tree);
                let drained = wait_readers(&readers, DRAIN_AFTER_KILL);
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
                    pid_started,
                    drained,
                );
            }
            Some("error") => {
                stop_tree(&slot, pid, &mut tree);
                let drained = wait_readers(&readers, DRAIN_AFTER_KILL);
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
                    pid_started,
                    drained,
                );
            }
            _ => thread::sleep(Duration::from_millis(25)),
        }
    };

    let drained = wait_readers(&readers, DRAIN_AFTER_EXIT);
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
        pid_started,
        drained,
    )
}

pub fn run(spec: &CommandSpec) -> ExecutionResult {
    let cancel = Arc::new(AtomicBool::new(false));
    let pause = Arc::new(AtomicBool::new(false));
    let slot = Arc::new(Mutex::new(None));
    let pid_slot = Arc::new(Mutex::new(None));
    let output = Arc::new(OutputBuffer::new());
    run_with_control(spec, cancel, pause, slot, &pid_slot, None, output)
}
