use crate::execution::{run_with_control, CommandSpec};
use crate::model::{Worker, WorkerSpec};
use crate::store::Store;
use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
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
                CommandSpec {
                    program: w.program.clone(),
                    args: w.args.clone(),
                    cwd: w.cwd.clone().map(PathBuf::from),
                    timeout_ms: w.timeout_ms,
                },
                w,
            )
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let slot = Arc::new(Mutex::new(None));
        let shared = Shared {
            child: slot.clone(),
            cancel: cancel.clone(),
        };
        let tx = self.tx.clone();
        let started_at = crate::model::now();
        let mut thread_worker = worker.clone();
        thread_worker.started_at = Some(started_at);
        let handle = thread::spawn(move || {
            let result = run_with_control(&spec, cancel, slot);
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
            worker.exit_code = result.exit_code;
            worker.stdout = result.stdout;
            worker.stderr = result.stderr;
            worker.timed_out = result.timed_out;
            worker.canceled = result.canceled;
            worker.ended_at = Some(crate::model::now());
            let _ = tx.send(Finished { worker });
        });
        self.running.insert(id.clone(), shared);
        if let Some(w) = self
            .store
            .data_mut()
            .workers
            .iter_mut()
            .find(|w| w.id == id)
        {
            w.status = "running".into();
            w.started_at = Some(started_at);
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
                if let Some(shared) = self.running.get(id) {
                    shared.cancel.store(true, Ordering::SeqCst);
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
            w.exit_code = None;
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
