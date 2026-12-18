use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_WORKERS: usize = 3;

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub workspace: String,
    pub status: String,
    pub created_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Turn {
    pub id: String,
    pub session_id: String,
    pub prompt: String,
    pub status: String,
    pub started_at: i64,
    pub completed_at: Option<i64>,
    pub response: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WorkerSpec {
    pub id: String,
    pub turn_id: String,
    pub title: String,
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub depends_on: Option<String>,
    #[serde(default)]
    pub workspace: Option<String>,
    #[serde(default)]
    pub allowed_roots: Vec<String>,
    pub timeout_ms: u64,
    #[serde(default)]
    pub max_output_bytes: u64,
    #[serde(default)]
    pub idle_timeout_ms: u64,
    #[serde(default)]
    pub repetition_threshold: usize,
}

impl WorkerSpec {
    pub fn new(
        turn_id: impl Into<String>,
        title: impl Into<String>,
        program: impl Into<String>,
        args: Vec<String>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            turn_id: turn_id.into(),
            title: title.into(),
            program: program.into(),
            args,
            cwd: None,
            depends_on: None,
            workspace: None,
            allowed_roots: Vec::new(),
            timeout_ms: 30_000,
            max_output_bytes: 8 * 1024 * 1024,
            idle_timeout_ms: 0,
            repetition_threshold: 50,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExecutionReceipt {
    pub attempt: u32,
    pub pid: Option<u32>,
    /// Creation time of `pid`, so a later reader can tell the recorded
    /// process apart from an unrelated one that reused the PID.
    #[serde(default)]
    pub pid_started: Option<u64>,
    pub started_at: i64,
    pub ended_at: i64,
    pub exit_code: Option<i32>,
    pub stdout_bytes: u64,
    pub stderr_bytes: u64,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    pub timed_out: bool,
    pub idle_timeout: bool,
    pub canceled: bool,
    pub repetition_detected: bool,
    pub repetition_detail: String,
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Worker {
    pub id: String,
    pub turn_id: String,
    pub title: String,
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub depends_on: Option<String>,
    #[serde(default)]
    pub workspace: Option<String>,
    #[serde(default)]
    pub allowed_roots: Vec<String>,
    pub timeout_ms: u64,
    #[serde(default)]
    pub max_output_bytes: u64,
    #[serde(default)]
    pub idle_timeout_ms: u64,
    #[serde(default)]
    pub repetition_threshold: usize,
    pub status: String,
    pub attempt: u32,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub created_at: i64,
    pub started_at: Option<i64>,
    pub ended_at: Option<i64>,
    pub timed_out: bool,
    pub canceled: bool,
    #[serde(default)]
    pub pid: Option<u32>,
    /// Creation time of `pid`. Recovery only terminates a recorded process
    /// when the live process with that PID still has this creation time.
    #[serde(default)]
    pub pid_started: Option<u64>,
    #[serde(default)]
    pub attempts: Vec<ExecutionReceipt>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub idle_timeout: bool,
    #[serde(default)]
    pub stdout_truncated: bool,
    #[serde(default)]
    pub stderr_truncated: bool,
    #[serde(default)]
    pub repetition_detected: bool,
    #[serde(default)]
    pub repetition_detail: String,
}

impl Worker {
    pub fn from_spec(spec: &WorkerSpec, attempt: u32) -> Self {
        Self {
            id: spec.id.clone(),
            turn_id: spec.turn_id.clone(),
            title: spec.title.clone(),
            program: spec.program.clone(),
            args: spec.args.clone(),
            cwd: spec.cwd.clone(),
            depends_on: spec.depends_on.clone(),
            workspace: spec.workspace.clone(),
            allowed_roots: spec.allowed_roots.clone(),
            timeout_ms: spec.timeout_ms,
            max_output_bytes: spec.max_output_bytes,
            idle_timeout_ms: spec.idle_timeout_ms,
            repetition_threshold: spec.repetition_threshold,
            status: "queued".into(),
            attempt,
            exit_code: None,
            stdout: String::new(),
            stderr: String::new(),
            created_at: now(),
            started_at: None,
            ended_at: None,
            timed_out: false,
            canceled: false,
            pid: None,
            pid_started: None,
            attempts: Vec::new(),
            last_error: None,
            idle_timeout: false,
            stdout_truncated: false,
            stderr_truncated: false,
            repetition_detected: false,
            repetition_detail: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct AppData {
    pub sessions: Vec<Session>,
    pub turns: Vec<Turn>,
    pub workers: Vec<Worker>,
}

/// Outcome of reconciling workers/turns left active by a previous process.
/// Recovery is never a replay: interrupted work is reported for inspection.
#[derive(Clone, Debug, Default)]
pub struct RecoveryReport {
    pub interrupted_workers: usize,
    pub interrupted_turns: usize,
    pub blocked_sessions: usize,
}

impl AppData {
    pub fn session(&self, id: &str) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }
    pub fn turn(&self, id: &str) -> Option<&Turn> {
        self.turns.iter().find(|t| t.id == id)
    }
    pub fn worker(&self, id: &str) -> Option<&Worker> {
        self.workers.iter().find(|w| w.id == id)
    }
    pub fn workers_for_turn(&self, turn_id: &str) -> Vec<Worker> {
        self.workers
            .iter()
            .filter(|w| w.turn_id == turn_id)
            .cloned()
            .collect()
    }
    pub fn latest_turn(&self, session_id: &str) -> Option<&Turn> {
        self.turns
            .iter()
            .filter(|t| t.session_id == session_id)
            .max_by_key(|t| t.started_at)
    }
}
