pub mod execution;
pub mod manager;
pub mod model;
pub mod security;
pub mod store;

use manager::Manager;
use model::{AppData, RecoveryReport, Session, Turn, Worker, WorkerSpec};
use std::time::Duration;

pub struct Core {
    manager: Manager,
    _lock: store::LockGuard,
    pub last_recovery: RecoveryReport,
}

impl Core {
    pub fn open(path: impl Into<std::path::PathBuf>) -> Result<Self, String> {
        let (store, lock) = store::Store::open_locked(path)?;
        let mut manager = Manager::new(store);
        // A previous process may have left workers in a live state. Their
        // outcome is uncertain; mark them interrupted and never replay them.
        let last_recovery = manager.recover_active()?;
        Ok(Self {
            manager,
            _lock: lock,
            last_recovery,
        })
    }

    pub fn recover_all(&mut self) -> Result<RecoveryReport, String> {
        let report = self.manager.recover_active()?;
        self.last_recovery = report.clone();
        Ok(report)
    }

    /// Stop every active worker and drain the manager. Call this before an
    /// intentional application shutdown so no child process is orphaned.
    pub fn shutdown(&mut self) -> Result<String, String> {
        let active: Vec<String> = self
            .manager
            .workers()
            .iter()
            .filter(|w| {
                matches!(
                    w.status.as_str(),
                    "queued" | "running" | "paused" | "stopping"
                )
            })
            .map(|w| w.id.clone())
            .collect();
        let mut errors = Vec::new();
        for id in active {
            if let Err(error) = self.manager.stop(&id) {
                errors.push(format!("{id}: {error}"));
            }
        }
        if !errors.is_empty() {
            return Err(format!(
                "shutdown could not stop workers: {}",
                errors.join("; ")
            ));
        }
        if !self.manager.wait_idle(Duration::from_secs(10))? {
            return Err("shutdown timed out waiting for workers to stop".into());
        }
        self.manager.store_mut().save()?;
        Ok("shutdown complete".into())
    }

    pub fn create_session(
        &mut self,
        title: impl Into<String>,
        workspace: impl Into<String>,
    ) -> Result<Session, String> {
        let session = Session {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.into(),
            workspace: workspace.into(),
            status: "ready".into(),
            created_at: model::now(),
        };
        self.manager
            .store_mut()
            .data_mut()
            .sessions
            .push(session.clone());
        self.manager.store_mut().save()?;
        Ok(session)
    }

    pub fn create_turn(
        &mut self,
        session_id: &str,
        prompt: impl Into<String>,
    ) -> Result<Turn, String> {
        if self.manager.store().data().session(session_id).is_none() {
            return Err("unknown session".into());
        }
        let turn = Turn {
            id: uuid::Uuid::new_v4().to_string(),
            session_id: session_id.into(),
            prompt: prompt.into(),
            status: "open".into(),
            started_at: model::now(),
            completed_at: None,
            response: String::new(),
        };
        self.manager.store_mut().data_mut().turns.push(turn.clone());
        self.manager.store_mut().save()?;
        Ok(turn)
    }

    pub fn submit_worker(&mut self, turn_id: &str, spec: WorkerSpec) -> Result<String, String> {
        if self.manager.store().data().turn(turn_id).is_none() {
            return Err("unknown turn".into());
        }
        self.manager.submit(spec)
    }

    pub fn pump(&mut self) -> Result<(), String> {
        self.manager.pump()?;
        self.refresh_turns()?;
        Ok(())
    }

    pub fn wait_idle(&mut self, timeout: Duration) -> Result<bool, String> {
        let idle = self.manager.wait_idle(timeout)?;
        self.refresh_turns()?;
        Ok(idle)
    }

    pub fn stop_worker(&mut self, id: &str) -> Result<String, String> {
        let result = self.manager.stop(id);
        self.refresh_turns()?;
        result
    }

    pub fn write_stdin(&mut self, id: &str, input: &str) -> Result<String, String> {
        let sender = self.manager.stdin_handle(id)?;
        sender
            .send(input.as_bytes().to_vec())
            .map_err(|_| "worker input closed".to_string())?;
        Ok("sent".into())
    }

    pub fn pause_worker(&mut self, id: &str) -> Result<String, String> {
        let result = self.manager.pause(id);
        self.refresh_turns()?;
        result
    }

    pub fn retry_worker(&mut self, id: &str) -> Result<String, String> {
        self.resume_worker(id)
    }

    pub fn resume_worker(&mut self, id: &str) -> Result<String, String> {
        let turn_id = self
            .manager
            .store()
            .data()
            .workers
            .iter()
            .find(|w| w.id == id)
            .map(|w| w.turn_id.clone())
            .ok_or("worker not found")?;
        if let Some(t) = self
            .manager
            .store_mut()
            .data_mut()
            .turns
            .iter_mut()
            .find(|t| t.id == turn_id)
        {
            if matches!(t.status.as_str(), "failed" | "blocked" | "stopped") {
                t.status = "open".into();
                t.completed_at = None;
            }
        }
        let result = self.manager.resume(id);
        self.refresh_turns()?;
        result
    }

    pub fn recover_session(&mut self, session_id: &str) -> Result<String, String> {
        let data: AppData = self.manager.snapshot();
        let workers = data.workers_for_turn(
            data.latest_turn(session_id)
                .map(|t| t.id.as_str())
                .unwrap_or(""),
        );
        let active: Vec<&str> = workers
            .iter()
            .filter(|w| matches!(w.status.as_str(), "queued" | "running" | "stopping"))
            .map(|w| w.id.as_str())
            .collect();
        if !active.is_empty() {
            return Err("active workers prevent recovery; stop them first".into());
        }
        let Some(turn) = data.latest_turn(session_id) else {
            if let Some(s) = self
                .manager
                .store_mut()
                .data_mut()
                .sessions
                .iter_mut()
                .find(|s| s.id == session_id)
            {
                s.status = "ready".into();
                self.manager.store_mut().save()?;
            }
            return Ok("session has no turn; marked ready; nothing replayed".into());
        };
        let all_terminal = data.workers_for_turn(&turn.id).iter().all(|w| {
            matches!(
                w.status.as_str(),
                "succeeded" | "failed" | "canceled" | "interrupted"
            )
        });
        if !all_terminal {
            return Err("workers are still active; reconcile them first".into());
        }
        let replay = turn.status == "succeeded";
        if !replay {
            if let Some(t) = self
                .manager
                .store_mut()
                .data_mut()
                .turns
                .iter_mut()
                .find(|t| t.id == turn.id)
            {
                if t.status == "open"
                    || t.status == "running"
                    || t.status == "interrupted"
                    || t.status == "blocked"
                {
                    t.status = "failed".into();
                    t.completed_at = Some(model::now());
                }
            }
        }
        if let Some(s) = self
            .manager
            .store_mut()
            .data_mut()
            .sessions
            .iter_mut()
            .find(|s| s.id == session_id)
        {
            s.status = "ready".into();
        }
        self.manager.store_mut().save()?;
        Ok(if replay {
            "latest turn completed; session marked ready; nothing replayed".into()
        } else {
            "interrupted/incomplete turn marked failed; no replay; inspect receipts and send a new instruction".into()
        })
    }

    fn refresh_turns(&mut self) -> Result<(), String> {
        let ids: Vec<String> = self
            .manager
            .store()
            .data()
            .turns
            .iter()
            .map(|t| t.id.clone())
            .collect();
        for id in ids {
            let (turn_id, session_id, status, workers) = {
                let data = self.manager.store().data();
                let Some(t) = data.turn(&id) else { continue };
                if t.status != "open" && t.status != "running" {
                    continue;
                }
                let ws = data.workers_for_turn(&id);
                if ws.is_empty() {
                    continue;
                }
                let all_terminal = ws.iter().all(|w| {
                    matches!(
                        w.status.as_str(),
                        "succeeded" | "failed" | "canceled" | "interrupted"
                    )
                });
                if !all_terminal {
                    continue;
                }
                let ok = ws.iter().all(|w| w.status == "succeeded");
                (
                    t.id.clone(),
                    t.session_id.clone(),
                    if ok { "succeeded" } else { "failed" }.to_string(),
                    ws,
                )
            };
            let _ = workers;
            if let Some(t) = self
                .manager
                .store_mut()
                .data_mut()
                .turns
                .iter_mut()
                .find(|t| t.id == turn_id)
            {
                t.status = status.clone();
                t.completed_at = Some(model::now());
                if status == "succeeded" {
                    if let Some(s) = self
                        .manager
                        .store_mut()
                        .data_mut()
                        .sessions
                        .iter_mut()
                        .find(|s| s.id == session_id)
                    {
                        s.status = "ready".into();
                    }
                } else if let Some(s) = self
                    .manager
                    .store_mut()
                    .data_mut()
                    .sessions
                    .iter_mut()
                    .find(|s| s.id == session_id)
                {
                    s.status = "blocked".into();
                }
                self.manager.store_mut().save()?;
            }
        }
        Ok(())
    }

    pub fn sessions(&self) -> Vec<Session> {
        self.manager.store().data().sessions.clone()
    }

    pub fn turns(&self) -> Vec<Turn> {
        self.manager.store().data().turns.clone()
    }

    pub fn workers(&self) -> Vec<Worker> {
        self.manager.store().data().workers.clone()
    }

    pub fn running_count(&self) -> usize {
        self.manager.running_count()
    }

    pub fn snapshot_for_cli(&self) -> AppData {
        self.manager.snapshot()
    }
}
