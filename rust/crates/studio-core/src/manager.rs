use crate::execution::{run_with_control, CommandSpec};
use crate::model::{Worker, WorkerSpec};
use crate::store::Store;
use std::{
    collections::{HashMap, VecDeque},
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
        let _ = self.start_ready()?;
        Ok(())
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
                let Some(w) = data.workers.iter().find(|w| &w.id == id) else {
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
                .find(|w| &w.id == &id)
                .unwrap()
                .clone();
            (
                {
                    let mut spec = CommandSpec::new(w.program.clone(), w.args.clone())
                        .timeout_ms(w.timeout_ms)
                        .max_output_bytes(w.max_output_bytes)
                        .idle_timeout_ms(w.idle_timeout_ms)
                        .repetition_threshold(w.repetition_threshold);
                    if let Some(cwd) = w.cwd.clone() {
                        spec = spec.cwd(cwd);
                    }
                    spec
                },
                w,
            )
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let slot = Arc::new(Mutex::new(None));
        let pid_slot = Arc::new(Mutex::new(None));
        let shared = Shared {
            child: slot.clone(),
            cancel: cancel.clone(),
        };
        let tx = self.tx.clone();
        let started_at = crate::model::now();
        let mut thread_worker = worker.clone();
        thread_worker.started_at = Some(started_at);
        let pid_slot_for_thread = pid_slot.clone();
        let handle = thread::spawn(move || {
            let result = run_with_control(&spec, cancel, slot, &pid_slot_for_thread);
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
            worker.stdout_truncated = result.stdout_truncated;
            worker.stderr_truncated = result.stderr_truncated;
            worker.repetition_detected = result.repetition_detected;
            worker.repetition_detail = result.repetition_detail.clone();
            worker.ended_at = Some(crate::model::now());
            let receipt = crate::model::ExecutionReceipt {
                attempt: worker.attempt,
                pid: worker.pid,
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
        let mut assigned_pid = None;
        for _ in 0..100 {
            if let Some(pid) = *pid_slot.lock().unwrap() {
                assigned_pid = Some(pid);
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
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
        }
        self.queue.retain(|x| x != &id);
        let _ = handle;
        self.store.save()?;
        Ok(true)
    }

    pub fn stop(&mut self, id: &str) -> Result<String, String> {
        let status = self
            .store
            .data()
            .workers
            .iter()
            .find(|w| &w.id == id)
            .ok_or("worker not found")?
            .status
            .clone();
        match status.as_str() {
            "running" => {
                let pid = self
                    .store
                    .data()
                    .workers
                    .iter()
                    .find(|w| w.id == id)
                    .and_then(|w| w.pid);
                if let Some(shared) = self.running.get(id) {
                    shared.cancel.store(true, Ordering::SeqCst);
                    if let Some(pid) = pid {
                        let _ = crate::execution::terminate_tree(pid);
                    }
                    if let Some(child) = shared.child.lock().unwrap().as_mut() {
                        let _ = child.kill();
                    }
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
            .find(|w| &w.id == id)
            .ok_or("worker not found")?
            .status
            .clone();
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

    /// Reconcile workers left in a live state by a previous process. Their
    /// outcome is uncertain, so they are recorded as interrupted and never
    /// replayed; the caller must inspect the receipt before retrying.
    pub fn reconcile_stale(&mut self) -> Result<usize, String> {
        let mut count = 0;
        for worker in self.store.data_mut().workers.iter_mut() {
            if !matches!(worker.status.as_str(), "running" | "stopping") {
                continue;
            }
            let attempt = worker.attempt;
            let pid = worker.pid;
            let created = worker.created_at;
            let started = worker.started_at.unwrap_or(created);
            let error =
                "stale worker from previous process; outcome uncertain; not replayed".to_string();
            worker.status = "interrupted".into();
            worker.canceled = true;
            worker.ended_at = Some(crate::model::now());
            worker.last_error = Some(error.clone());
            worker.attempts.push(crate::model::ExecutionReceipt {
                attempt,
                pid,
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
            count += 1;
        }
        if count > 0 {
            self.store.save()?;
        }
        Ok(count)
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
