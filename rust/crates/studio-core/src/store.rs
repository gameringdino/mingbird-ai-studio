use crate::model::AppData;
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
struct Disk {
    version: u32,
    data: AppData,
}

#[derive(Clone)]
pub struct Store {
    path: PathBuf,
    data: AppData,
}

impl Store {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, String> {
        let path = path.into();
        let data = if path.exists() {
            let text =
                fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
            let disk: Disk = serde_json::from_str(&text)
                .map_err(|e| format!("parse {}: {e}", path.display()))?;
            if disk.version != 1 {
                return Err(format!("unsupported store version {}", disk.version));
            }
            disk.data
        } else {
            AppData::default()
        };
        let store = Self {
            path: path.clone(),
            data,
        };
        store.save()?;
        Ok(store)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn data(&self) -> &AppData {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut AppData {
        &mut self.data
    }

    pub fn save(&self) -> Result<(), String> {
        let disk = Disk {
            version: 1,
            data: self.data.clone(),
        };
        let text = serde_json::to_string_pretty(&disk).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("json.tmp");
        let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        drop(f);
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }
}

/// Owns the per-store lock. Dropping it removes the lock only when this process
/// created it; a stale lock left by a crashed process is reclaimed on open.
pub struct LockGuard {
    path: PathBuf,
    owned: bool,
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        if self.owned {
            let _ = fs::remove_file(&self.path);
        }
    }
}

impl Store {
    /// Open a store while holding an exclusive lock keyed to this process and
    /// its start time. A second live instance is rejected instead of silently
    /// corrupting receipts or killing a predecessor's workers.
    pub fn open_locked(path: impl Into<PathBuf>) -> Result<(Self, LockGuard), String> {
        let path = path.into();
        let lock_path = path.with_extension("lock");
        let guard = acquire_lock(&lock_path)?;
        let store = Store::open(&path)?;
        Ok((store, guard))
    }
}

fn acquire_lock(lock_path: &Path) -> Result<LockGuard, String> {
    for _ in 0..3 {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(lock_path)
        {
            Ok(mut file) => {
                let pid = std::process::id();
                let started = process_creation_time();
                if let Err(error) = writeln!(file, "{pid}\n{started}\n") {
                    let _ = fs::remove_file(lock_path);
                    return Err(format!(
                        "cannot write lock {}: {error}",
                        lock_path.display()
                    ));
                }
                let _ = file.sync_all();
                drop(file);
                return Ok(LockGuard {
                    path: lock_path.to_path_buf(),
                    owned: true,
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let content = fs::read_to_string(lock_path).ok();
                let alive = content
                    .as_deref()
                    .and_then(parse_lock)
                    .map(|(pid, started)| process_matches(pid, started))
                    .unwrap_or(false);
                if alive {
                    return Err(format!(
                        "another instance holds lock {}",
                        lock_path.display()
                    ));
                }
                let _ = fs::remove_file(lock_path);
            }
            Err(error) => {
                return Err(format!(
                    "cannot create lock {}: {error}",
                    lock_path.display()
                ))
            }
        }
    }
    Err(format!("could not acquire lock {}", lock_path.display()))
}

fn parse_lock(content: &str) -> Option<(u32, u64)> {
    let mut lines = content.lines();
    let pid = lines.next()?.trim().parse().ok()?;
    let started = lines.next()?.trim().parse().ok()?;
    Some((pid, started))
}

#[cfg(windows)]
mod process_identity {
    use std::os::windows::raw::HANDLE;

    #[repr(C)]
    struct FileTime {
        low_datetime: u32,
        high_datetime: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> HANDLE;
        fn GetProcessTimes(
            process: HANDLE,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn OpenProcess(desired_access: u32, inherit_handle: i32, process_id: u32) -> HANDLE;
        fn CloseHandle(handle: HANDLE) -> i32;
    }

    fn file_time(value: &FileTime) -> u64 {
        ((value.high_datetime as u64) << 32) | value.low_datetime as u64
    }

    pub fn current_creation() -> u64 {
        // SAFETY: GetCurrentProcess returns a pseudo-handle valid for the
        // lifetime of the process; GetProcessTimes writes to initialized stack
        // memory and the handle is not closed because it is a pseudo-handle.
        let process = unsafe { GetCurrentProcess() };
        let mut creation = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let mut exit = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let mut kernel = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let mut user = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let ok =
            unsafe { GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) };
        if ok == 0 {
            0
        } else {
            file_time(&creation)
        }
    }

    pub fn process_creation(pid: u32) -> Option<u64> {
        // SAFETY: the handle is opened with query access and closed on every
        // path; a null/invalid handle is rejected before use.
        let handle = unsafe { OpenProcess(0x1000, 0, pid) };
        if handle.is_null() || handle as isize == -1 {
            return None;
        }
        let mut creation = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let mut exit = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let mut kernel = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let mut user = FileTime {
            low_datetime: 0,
            high_datetime: 0,
        };
        let ok =
            unsafe { GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user) };
        // SAFETY: handle was returned by OpenProcess and is valid here.
        let closed = unsafe { CloseHandle(handle) };
        if ok == 0 || closed == 0 {
            None
        } else {
            Some(file_time(&creation))
        }
    }
}

#[cfg(unix)]
fn stat_starttime(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    // Field 22 (starttime) is the 20th token after the comm field, which is
    // terminated by ')'. Skip state and the preceding 18 fields.
    let after_comm = text.rsplit_once(')')?.1;
    let mut fields = after_comm.split_whitespace();
    fields.next()?;
    for _ in 0..19 {
        fields.next()?;
    }
    fields.next()?.parse().ok()
}

#[cfg(unix)]
fn current_process_file() -> PathBuf {
    PathBuf::from("/proc/self/stat")
}

#[cfg(unix)]
fn process_file(pid: u32) -> PathBuf {
    PathBuf::from(format!("/proc/{pid}/stat"))
}

fn process_creation_time() -> u64 {
    #[cfg(windows)]
    {
        process_identity::current_creation()
    }
    #[cfg(unix)]
    {
        stat_starttime(&current_process_file()).unwrap_or(0)
    }
}

/// Creation time of a live process, in the same units `process_matches`
/// compares against. `None` when the process does not exist or cannot be
/// queried.
pub(crate) fn process_start_time(pid: u32) -> Option<u64> {
    #[cfg(windows)]
    {
        process_identity::process_creation(pid)
    }
    #[cfg(unix)]
    {
        stat_starttime(&process_file(pid))
    }
}

pub(crate) fn process_matches(pid: u32, started: u64) -> bool {
    #[cfg(windows)]
    {
        process_identity::process_creation(pid) == Some(started)
    }
    #[cfg(unix)]
    {
        started != 0 && stat_starttime(&process_file(pid)) == Some(started)
    }
}
