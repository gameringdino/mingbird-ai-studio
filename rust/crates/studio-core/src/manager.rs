use crate::execution::{run_with_control, CommandSpec, OutputBuffer};
use crate::model::{RecoveryReport, Worker, WorkerSpec};
use crate::store::Store;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    process::Child,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

const POLL_MS: u64 = 50;

struct Shared {
    child: Arc<Mutex<Option<Child>>>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    input: mpsc::Sender<Vec<u8>>,
    /// Live output of the running process.
    output: Arc<OutputBuffer>,
    /// Byte counts already copied into the worker row.
    seen: (usize, usize),
    /// Set by the execution thread once the child is spawned.
    pid_slot: Arc<Mutex<Option<u32>>>,
}

struct Finished {
    worker: Worker,
}

pub struct Manager {
    store: Store,
    order: Vec<String>,
    running: HashMap<String, Shared>,
    queue: VecDeque<String>,
    tx: mpsc::Sender<Finished>,
    rx: Arc<Mutex<mpsc::Receiver<Finished>>>,
}

impl Manager {
    pub fn new(store: Store) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            store,
            order: Vec::new(),
            running: HashMap::new(),
            queue: VecDeque::new(),
            tx,
            rx: Arc::new(Mutex::new(rx)),
        }
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn submit(&mut self, spec: WorkerSpec) -> Result<String, String> {
        let worker = Worker::from_spec(&spec, 1);
        self.order.push(worker.id.clone());
        self.queue.push_back(worker.id.clone());
        self.store.data_mut().workers.push(worker);
        self.store.save()?;
        self.pump()?;
        Ok(spec.id)
    }

    /// Non-blocking drain/start cycle. Call repeatedly (or wait_idle) from the
    /// UI/CLI; never block a UI thread on a worker.
    pub fn pump(&mut self) -> Result<(), String> {
        while let Ok(finished) = self.rx.lock().unwrap().try_recv() {
            let id = finished.worker.id.clone();
            if let Some(worker) = self
                .store
                .data_mut()
                .workers
                .iter_mut()
                .find(|w| w.id == finished.worker.id)
            {
                *worker = finished.worker;
            }
            self.running.remove(&id);
            self.queue.retain(|x| x != &id);
            self.store.save()?;
        }
        if self.refresh_live_output() {
            self.store.save()?;
        }
        let _ = self.start_ready()?;
        Ok(())
    }

    /// Copy output captured so far into each running worker's row, so
    /// readers see it while the worker runs. Output is kept in memory only:
    /// the row is persisted with its final output when the worker finishes.
    ///
    /// Also records a PID that was not yet known when the worker started
    /// (spawning can take longer than the start-up wait). Returns true when
    /// a PID was recorded, so the caller persists it for crash recovery.
    fn refresh_live_output(&mut self) -> bool {
        let mut pid_recorded = false;
        for (id, shared) in self.running.iter_mut() {
            let late_pid = *shared.pid_slot.lock().unwrap();
            if let Some(pid) = late_pid {
                if let Some(w) = self
                    .store
                    .data_mut()
                    .workers
                    .iter_mut()
                    .find(|w| &w.id == id && w.pid.is_none())
                {
                    w.pid = Some(pid);
                    w.pid_started = crate::store::process_start_time(pid);
                    pid_recorded = true;
                }
            }
            let lens = shared.output.lens();
            if lens == shared.seen {
                continue;
            }
            shared.seen = lens;
            let (stdout, stderr) = shared.output.snapshot();
            if let Some(w) = self
                .store
                .data_mut()
                .workers
                .iter_mut()
                .find(|w| &w.id == id)
            {
                w.stdout = stdout;
                w.stderr = stderr;
            }
        }
        pid_recorded
    }

    pub fn wait_idle(&mut self, timeout: Duration) -> Result<bool, String> {
        let start = Instant::now();
        loop {
            self.pump()?;
            if self.running.is_empty() && self.queue.is_empty() {
                return Ok(true);
            }
            if start.elapsed() >= timeout {
                return Ok(false);
            }
            thread::sleep(Duration::from_millis(POLL_MS));
        }
    }

    fn start_ready(&mut self) -> Result<bool, String> {
        if self.running.len() >= crate::model::MAX_WORKERS {
            return Ok(false);
        }
        let ready = {
            let data = self.store.data();
            let mut found = None;
            for id in self.queue.iter() {
                let Some(w) = data.workers.iter().find(|w| w.id == *id) else {
                    continue;
                };
                if w.status != "queued" {
                    continue;
                }
                let ready = match &w.depends_on {
                    None => true,
                    Some(dep) => data
                        .workers
                        .iter()
                        .find(|x| &x.id == dep)
                        .map(|d| d.status == "succeeded")
                        .unwrap_or(false),
                };
                if ready {
                    found = Some(id.clone());
                    break;
                }
            }
            found
        };
        let Some(id) = ready else {
            return Ok(false);
        };
        let (spec, worker) = {
            let w = self
                .store
                .data()
                .workers
                .iter()
                .find(|w| w.id == id)
                .unwrap()
                .clone();
            (
                {
                    let mut spec = CommandSpec::new(w.program.clone(), w.args.clone())
                        .timeout_ms(w.timeout_ms)
                        .max_output_bytes(w.max_output_bytes)
                        .idle_timeout_ms(w.idle_timeout_ms)
                        .repetition_threshold(w.repetition_threshold);
                    if let Some(workspace) = &w.workspace {
                        spec = spec.workspace(workspace.clone());
                    }
                    for root in &w.allowed_roots {
                        spec = spec.allowed_root(root.clone());
                    }
                    if let Some(cwd) = w.cwd.clone() {
                        spec = spec.cwd(cwd);
                    }
                    spec
                },
                w,
            )
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let pause = Arc::new(AtomicBool::new(false));
        let slot = Arc::new(Mutex::new(None));
        let pid_slot = Arc::new(Mutex::new(None));
        let (input_tx, input_rx) = mpsc::channel::<Vec<u8>>();
        let output = Arc::new(OutputBuffer::new());
        let output_for_thread = output.clone();
        let shared = Shared {
            child: slot.clone(),
            cancel: cancel.clone(),
            pause: pause.clone(),
            input: input_tx,
            output,
            seen: (0, 0),
            pid_slot: pid_slot.clone(),
        };
        let tx = self.tx.clone();
        let started_at = crate::model::now();
        let mut thread_worker = worker.clone();
        thread_worker.started_at = Some(started_at);
        let pid_slot_for_thread = pid_slot.clone();
        let handle = thread::spawn(move || {
            let result = run_with_control(
                &spec,
                cancel,
                pause,
                slot,
                &pid_slot_for_thread,
                Some(input_rx),
                output_for_thread,
            );
            let mut worker = thread_worker;
            worker.status = if result.canceled {
                "canceled".into()
            } else if result.timed_out {
                "failed".into()
            } else if result.exit_code == Some(0) {
                "succeeded".into()
            } else {
                "failed".into()
            };
            let stdout_bytes = result.stdout.len() as u64;
            let stderr_bytes = result.stderr.len() as u64;
            worker.exit_code = result.exit_code;
            worker.stdout = result.stdout;
            worker.stderr = result.stderr;
            worker.timed_out = result.timed_out;
            worker.idle_timeout = result.idle_timeout;
            worker.canceled = result.canceled;
            worker.pid = Some(result.pid);
            worker.pid_started = result.pid_started;
            worker.stdout_truncated = result.stdout_truncated;
            worker.stderr_truncated = result.stderr_truncated;
            worker.repetition_detected = result.repetition_detected;
            worker.repetition_detail = result.repetition_detail.clone();
            worker.ended_at = Some(crate::model::now());
            let receipt = crate::model::ExecutionReceipt {
                attempt: worker.attempt,
                pid: worker.pid,
                pid_started: worker.pid_started,
                started_at: worker.started_at.unwrap_or(worker.created_at),
                ended_at: worker.ended_at.unwrap_or(crate::model::now()),
                exit_code: result.exit_code,
                stdout_bytes,
                stderr_bytes,
                stdout_truncated: result.stdout_truncated,
                stderr_truncated: result.stderr_truncated,
                timed_out: result.timed_out,
                idle_timeout: result.idle_timeout,
                canceled: result.canceled,
                repetition_detected: result.repetition_detected,
                repetition_detail: result.repetition_detail.clone(),
                error: result.error.clone(),
            };
            worker.attempts.push(receipt);
            if result.repetition_detected {
                worker.last_error = Some(result.repetition_detail.clone());
            } else if let Some(error) = result.error.as_ref() {
                worker.last_error = Some(error.clone());
            }
            let _ = tx.send(Finished { worker });
        });
        self.running.insert(id.clone(), shared);
        // The execution thread writes the child pid as soon as it spawns the
        // process. Publish it to the durable worker row so external cancellation
        // and crash reconciliation can address the exact process tree.
        // Usually ready within milliseconds; a slow spawn that misses this
        // deadline is recorded later by `refresh_live_output`.
        let mut assigned_pid = None;
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if let Some(pid) = *pid_slot.lock().unwrap() {
                assigned_pid = Some(pid);
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        let assigned_started = assigned_pid.and_then(crate::store::process_start_time);
        if let Some(w) = self
            .store
            .data_mut()
            .workers
            .iter_mut()
            .find(|w| w.id == id)
        {
            w.status = "running".into();
            w.started_at = Some(started_at);
            w.pid = assigned_pid;
            w.pid_started = assigned_started;
        }
        self.queue.retain(|x| x != &id);
        let _ = handle;
        self.store.save()?;
        Ok(true)
    }

    pub fn stdin_handle(&self, id: &str) -> Result<&mpsc::Sender<Vec<u8>>, String> {
        self.running
            .get(id)
            .map(|shared| &shared.input)
            .ok_or_else(|| format!("worker is not running: {id}"))
    }

    pub fn pause(&mut self, id: &str) -> Result<String, String> {
        let status = self
            .store
            .data()
            .workers
            .iter()
            .find(|w| w.id == id)
            .ok_or("worker not found")?
            .status
            .clone();
        match status.as_str() {
            "running" => {
                let shared = self.running.get(id).ok_or("worker is not running")?;
                shared.pause.store(true, Ordering::SeqCst);
                if let Some(w) = self
                    .store
                    .data_mut()
                    .workers
                    .iter_mut()
                    .find(|w| w.id == id)
                {
                    w.status = "paused".into();
                }
                self.store.save()?;
                Ok("paused".into())
            }
            "queued" => {
                self.queue.retain(|x| x != id);
                if let Some(w) = self
                    .store
                    .data_mut()
                    .workers
                    .iter_mut()
                    .find(|w| w.id == id)
                {
                    w.status = "paused".into();
                }
                self.store.save()?;
                Ok("paused".into())
            }
            _ => Err(format!("worker is not pausable: {status}")),
        }
    }

    pub fn stop(&mut self, id: &str) -> Result<String, String> {
        let status = self
            .store
            .data()
            .workers
            .iter()
            .find(|w| w.id == id)
            .ok_or("worker not found")?
            .status
            .clone();
        match status.as_str() {
            "running" | "paused" => {
                let pid = self
                    .store
                    .data()
                    .workers
                    .iter()
                    .find(|w| w.id == id)
                    .and_then(|w| w.pid);
                if let Some(shared) = self.running.get(id) {
                    shared.pause.store(false, Ordering::SeqCst);
                    shared.cancel.store(true, Ordering::SeqCst);
                    if let Some(pid) = pid {
                        let _ = crate::execution::terminate_tree(pid);
                    }
                    if let Some(child) = shared.child.lock().unwrap().as_mut() {
                        let _ = child.kill();
                    }
                } else {
                    self.queue.retain(|x| x != id);
                }
                if let Some(w) = self
                    .store
                    .data_mut()
                    .workers
                    .iter_mut()
                    .find(|w| w.id == id)
                {
                    w.status = "canceled".into();
                    w.canceled = true;
                    w.ended_at = Some(crate::model::now());
                }
                self.store.save()?;
                Ok("canceled".into())
            }
            "queued" => {
                self.queue.retain(|x| x != id);
                if let Some(w) = self
                    .store
                    .data_mut()
                    .workers
                    .iter_mut()
                    .find(|w| w.id == id)
                {
                    w.status = "canceled".into();
                    w.canceled = true;
                    w.ended_at = Some(crate::model::now());
                }
                self.store.save()?;
                Ok("canceled".into())
            }
            _ => Ok(status),
        }
    }

    pub fn resume(&mut self, id: &str) -> Result<String, String> {
        let status = self
            .store
            .data()
            .workers
            .iter()
            .find(|w| w.id == id)
            .ok_or("worker not found")?
            .status
            .clone();
        if status == "paused" {
            if self.running.contains_key(id) {
                if let Some(shared) = self.running.get(id) {
                    shared.pause.store(false, Ordering::SeqCst);
                }
                if let Some(w) = self
                    .store
                    .data_mut()
                    .workers
                    .iter_mut()
                    .find(|w| w.id == id)
                {
                    w.status = "running".into();
                    w.canceled = false;
                    w.ended_at = None;
                }
                self.store.save()?;
                return Ok("resumed".into());
            }
            if let Some(w) = self
                .store
                .data_mut()
                .workers
                .iter_mut()
                .find(|w| w.id == id)
            {
                w.status = "queued".into();
                w.canceled = false;
            }
            if !self.order.iter().any(|x| x == id) {
                self.order.push(id.into());
            }
            self.queue.push_back(id.into());
            self.store.save()?;
            self.pump()?;
            return Ok("queued".into());
        }
        if !matches!(status.as_str(), "canceled" | "failed" | "stopped") {
            return Err(format!("worker is not resumable: {status}"));
        }
        if let Some(w) = self
            .store
            .data_mut()
            .workers
            .iter_mut()
            .find(|w| w.id == id)
        {
            w.status = "queued".into();
            w.attempt += 1;
            w.canceled = false;
            w.timed_out = false;
            w.idle_timeout = false;
            w.stdout_truncated = false;
            w.stderr_truncated = false;
            w.repetition_detected = false;
            w.repetition_detail.clear();
            w.exit_code = None;
            w.stdout.clear();
            w.stderr.clear();
            w.pid = None;
            w.pid_started = None;
            w.last_error = None;
            w.started_at = None;
            w.ended_at = None;
        }
        if !self.order.iter().any(|x| x == id) {
            self.order.push(id.into());
        }
        self.queue.push_back(id.into());
        self.store.save()?;
        self.pump()?;
        Ok("queued".into())
    }

    /// Reconcile workers/turns left active by a previous process. Their outcome
    /// is uncertain, so they are recorded as interrupted and never replayed;
    /// any recorded process tree is terminated before the new owner proceeds.
    pub fn recover_active(&mut self) -> Result<RecoveryReport, String> {
        let mut report = RecoveryReport::default();
        let active_statuses = ["queued", "running", "stopping", "paused"];
        let active_turns: HashSet<String> = self
            .store
            .data()
            .workers
            .iter()
            .filter(|w| active_statuses.contains(&w.status.as_str()))
            .map(|w| w.turn_id.clone())
            .collect();

        for worker in self.store.data_mut().workers.iter_mut() {
            if !active_statuses.contains(&worker.status.as_str()) {
                continue;
            }
            // Only terminate the recorded process when the live process with
            // that PID is provably the same one (same creation time). A PID
            // left by a crashed run may since have been reused by an
            // unrelated process, and killing its tree would be destructive.
            let termination = match (worker.pid, worker.pid_started) {
                (Some(pid), Some(started)) if crate::store::process_matches(pid, started) => {
                    match crate::execution::terminate_tree(pid) {
                        Ok(()) => "recorded process tree terminated".to_string(),
                        Err(e) => format!("could not terminate recorded process tree: {e}"),
                    }
                }
                (Some(_), Some(_)) => "recorded process has already exited".to_string(),
                (Some(_), None) => {
                    "recorded process left running: its identity was not recorded, so the PID may belong to an unrelated process".to_string()
                }
                (None, _) => "no process was recorded".to_string(),
            };
            let attempt = worker.attempt;
            let pid = worker.pid;
            let pid_started = worker.pid_started;
            let created = worker.created_at;
            let started = worker.started_at.unwrap_or(created);
            let error = format!(
                "interrupted during application recovery; outcome uncertain; not replayed; {termination}"
            );
            worker.status = "interrupted".into();
            worker.canceled = true;
            worker.ended_at = Some(crate::model::now());
            worker.last_error = Some(error.clone());
            worker.attempts.push(crate::model::ExecutionReceipt {
                attempt,
                pid,
                pid_started,
                started_at: started,
                ended_at: worker.ended_at.unwrap_or(created),
                exit_code: None,
                stdout_bytes: worker.stdout.len() as u64,
                stderr_bytes: worker.stderr.len() as u64,
                stdout_truncated: worker.stdout_truncated,
                stderr_truncated: worker.stderr_truncated,
                timed_out: false,
                idle_timeout: false,
                canceled: true,
                repetition_detected: false,
                repetition_detail: String::new(),
                error: Some(error),
            });
            report.interrupted_workers += 1;
        }

        for turn in self.store.data_mut().turns.iter_mut() {
            if active_turns.contains(&turn.id) && turn.status != "interrupted" {
                turn.status = "interrupted".into();
                turn.completed_at = Some(crate::model::now());
                report.interrupted_turns += 1;
            }
        }

        let blocked_sessions: HashSet<String> = self
            .store
            .data()
            .turns
            .iter()
            .filter(|turn| turn.status == "interrupted")
            .map(|turn| turn.session_id.clone())
            .collect();
        for session in self.store.data_mut().sessions.iter_mut() {
            if blocked_sessions.contains(&session.id) && session.status != "blocked" {
                session.status = "blocked".into();
                report.blocked_sessions += 1;
            }
        }

        if report.interrupted_workers > 0
            || report.interrupted_turns > 0
            || report.blocked_sessions > 0
        {
            self.store.save()?;
        }
        Ok(report)
    }

    pub fn reconcile_stale(&mut self) -> Result<usize, String> {
        let report = self.recover_active()?;
        Ok(report.interrupted_workers)
    }

    pub fn retry(&mut self, id: &str) -> Result<String, String> {
        self.resume(id)
    }

    pub fn workers(&self) -> Vec<Worker> {
        self.store.data().workers.clone()
    }

    pub fn running_count(&self) -> usize {
        self.running.len()
    }

    pub fn snapshot(&self) -> crate::model::AppData {
        self.store.data().clone()
    }

    pub fn store_mut(&mut self) -> &mut crate::store::Store {
        &mut self.store
    }
}
