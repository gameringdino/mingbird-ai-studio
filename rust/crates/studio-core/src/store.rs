use crate::model::AppData;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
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

/// Owns the per-store lock.
///
/// Ownership is decided by an OS-level exclusive lock on the lock file, not by
/// the lock file's contents. The kernel grants that lock to one holder at a
/// time and releases it automatically when the holder dies, so a lock left by
/// a crashed process is reclaimed by the next opener without any bookkeeping.
/// The file body records the owner's pid and start time for diagnostics and
/// for recognising instances that predate this protocol.
///
/// The lock file is never deleted: as long as one stable file stays on disk
/// every contender locks the same object, so the OS lock alone can decide who
/// wins. Removing it would let a late contender lock a file that is no longer
/// the one on disk while another process still holds it.
pub struct LockGuard {
    /// Kept alive for the whole lifetime of the guard: the OS lock is released
    /// when this handle is closed.
    _file: File,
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
    // The lock file is opened, never created exclusively and never deleted, so
    // every contender works on the same file object.
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)
        .map_err(|error| format!("cannot open lock {}: {error}", lock_path.display()))?;

    // The OS lock is the arbiter. It is granted to exactly one holder: a
    // second handle for the same lock file is refused as well, also from
    // inside the same process, and the kernel releases it when the holder
    // dies. Nothing has to be guessed from the file contents, so a lock that
    // is still being written can never be mistaken for a stale one.
    match file.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => {
            return Err(format!(
                "another instance holds lock {}",
                lock_path.display()
            ));
        }
        Err(error) => {
            return Err(format!("cannot lock {}: {error:?}", lock_path.display()));
        }
    }

    // The OS lock is ours. A recorded owner that is still alive but does not
    // hold the OS lock belongs to an instance that predates this protocol;
    // honour it instead of running beside it.
    if let Some((pid, started)) = read_lock_owner(&mut file) {
        if pid != std::process::id() && process_matches(pid, started) {
            return Err(format!(
                "another instance (pid {pid}) holds lock {}",
                lock_path.display()
            ));
        }
    }

    // Record this instance as the owner while the lock is held.
    let pid = std::process::id();
    let started = process_creation_time();
    file.set_len(0)
        .map_err(|error| format!("cannot truncate lock {}: {error}", lock_path.display()))?;
    file.seek(SeekFrom::Start(0))
        .map_err(|error| format!("cannot rewind lock {}: {error}", lock_path.display()))?;
    write!(file, "{pid}\n{started}\n")
        .map_err(|error| format!("cannot write lock {}: {error}", lock_path.display()))?;
    file.sync_all()
        .map_err(|error| format!("cannot sync lock {}: {error}", lock_path.display()))?;

    Ok(LockGuard { _file: file })
}

/// Reads the owner recorded in the lock file, if it holds a complete record.
fn read_lock_owner(file: &mut File) -> Option<(u32, u64)> {
    file.seek(SeekFrom::Start(0)).ok()?;
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    parse_lock(&text)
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
