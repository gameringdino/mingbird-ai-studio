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
    pub timeout_ms: u64,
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
            timeout_ms: 30_000,
        }
    }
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
    pub timeout_ms: u64,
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
            timeout_ms: spec.timeout_ms,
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
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct AppData {
    pub sessions: Vec<Session>,
    pub turns: Vec<Turn>,
    pub workers: Vec<Worker>,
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
