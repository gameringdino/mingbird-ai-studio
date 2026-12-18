//! Regression tests for the lock races in `store::acquire_lock`.
//!
//! Race 1: two processes see the same stale lock, both delete it and both
//! create their own, so both believe they hold the lock.
//!
//! Race 2: the lock file is created before the owner identity is written
//! into it. A process that reads it in between sees a partial file, decides
//! the lock is stale and removes a live lock.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use studio_core::store::Store;

const CONTESTANTS: usize = 6;
const ROUNDS: usize = 3;
const CHILD_TIMEOUT: Duration = Duration::from_secs(60);

const PATH_ENV: &str = "STUDIO_LOCK_CONTEST_PATH";
const READY_ENV: &str = "STUDIO_LOCK_CONTEST_READY";
const GO_ENV: &str = "STUDIO_LOCK_CONTEST_GO";
const RESULT_ENV: &str = "STUDIO_LOCK_CONTEST_RESULT";
const RELEASE_ENV: &str = "STUDIO_LOCK_CONTEST_RELEASE";
const ID_ENV: &str = "STUDIO_LOCK_CONTEST_ID";

fn temp_dir(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("studio-core-lock-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn wait_for(path: &Path, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

fn wait_for_count(dir: &Path, count: usize, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let seen = std::fs::read_dir(dir)
            .map(|entries| entries.count())
            .unwrap_or(0);
        if seen >= count {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

/// Runs in a child process spawned by
/// `several_contenders_starting_at_once_leave_exactly_one_lock_holder`.
/// Without the environment marker there is nothing to do.
#[test]
fn lock_contestant_child() {
    let Ok(store_path) = std::env::var(PATH_ENV) else {
        return;
    };
    let id = std::env::var(ID_ENV).unwrap_or_default();
    let ready = PathBuf::from(std::env::var(READY_ENV).unwrap());
    let go = PathBuf::from(std::env::var(GO_ENV).unwrap());
    let results = PathBuf::from(std::env::var(RESULT_ENV).unwrap());
    let release = PathBuf::from(std::env::var(RELEASE_ENV).unwrap());

    std::fs::write(ready.join(format!("ready-{id}")), "ready").unwrap();
    assert!(wait_for(&go, CHILD_TIMEOUT), "go signal never arrived");

    let (outcome, guard) = match Store::open_locked(PathBuf::from(&store_path)) {
        Ok((_store, guard)) => ("acquired", Some(guard)),
        Err(_) => ("rejected", None),
    };
    std::fs::write(results.join(format!("result-{id}")), outcome).unwrap();

    // The winner keeps the lock until the parent ends the round, so a late
    // contender cannot win simply because the winner exited first.
    if let Some(guard) = guard {
        assert!(
            wait_for(&release, CHILD_TIMEOUT),
            "release signal never arrived"
        );
        drop(guard);
    }
}

/// Several processes start at once against a lock left behind by a dead
/// process. Exactly one of them may end up holding the lock.
#[test]
fn several_contenders_starting_at_once_leave_exactly_one_lock_holder() {
    let dir = temp_dir("race");
    let store_path = dir.join("store.json");
    let lock_path = store_path.with_extension("lock");
    let exe = std::env::current_exe().unwrap();

    for round in 0..ROUNDS {
        // A lock left behind by a process that no longer exists.
        std::fs::write(&lock_path, "999999\n0\n").unwrap();
        let ready = dir.join(format!("ready-{round}"));
        let results = dir.join(format!("results-{round}"));
        let go = dir.join(format!("go-{round}"));
        let release = dir.join(format!("release-{round}"));
        std::fs::create_dir_all(&ready).unwrap();
        std::fs::create_dir_all(&results).unwrap();

        let mut children: Vec<Child> = (0..CONTESTANTS)
            .map(|id| {
                Command::new(&exe)
                    .args(["--exact", "lock_contestant_child", "--nocapture"])
                    .env(PATH_ENV, &store_path)
                    .env(READY_ENV, &ready)
                    .env(GO_ENV, &go)
                    .env(RESULT_ENV, &results)
                    .env(RELEASE_ENV, &release)
                    .env(ID_ENV, id.to_string())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap()
            })
            .collect();

        assert!(
            wait_for_count(&ready, CONTESTANTS, CHILD_TIMEOUT),
            "contenders never became ready in round {round}"
        );
        std::fs::write(&go, "go").unwrap();
        assert!(
            wait_for_count(&results, CONTESTANTS, CHILD_TIMEOUT),
            "contenders never reported a result in round {round}"
        );

        let mut acquired = 0;
        let mut rejected = 0;
        for entry in std::fs::read_dir(&results).unwrap() {
            let outcome = std::fs::read_to_string(entry.unwrap().path()).unwrap();
            match outcome.as_str() {
                "acquired" => acquired += 1,
                "rejected" => rejected += 1,
                other => panic!("unexpected contender outcome {other:?}"),
            }
        }
        assert_eq!(
            acquired, 1,
            "exactly one contender must hold the lock in round {round}"
        );
        assert_eq!(
            rejected,
            CONTESTANTS - 1,
            "every other contender must be rejected in round {round}"
        );

        std::fs::write(&release, "release").unwrap();
        for child in children.iter_mut() {
            child.wait().unwrap();
        }
    }
}

/// A lock that is still being written is not a stale lock: it must never be
/// taken over, and it must never be removed by a contender.
#[test]
fn half_written_lock_file_is_never_treated_as_stale() {
    let dir = temp_dir("half-written");
    let store_path = dir.join("store.json");
    let lock_path = store_path.with_extension("lock");

    // A live instance created the lock file and has not finished writing its
    // owner identity into it yet.
    let mut holder = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    holder.write_all(b"4242").unwrap();
    holder.flush().unwrap();
    holder.try_lock().unwrap();

    let second = Store::open_locked(&store_path);
    assert!(
        second.is_err(),
        "a lock that is still being written must not be treated as stale"
    );
    assert!(
        lock_path.exists(),
        "a live lock file must not be removed by a contender"
    );

    // The holder is gone now, so the file can be read again: it must still
    // hold the partial content, which proves the contender did not take it
    // over and rewrite it.
    drop(holder);
    assert_eq!(
        std::fs::read_to_string(&lock_path).unwrap(),
        "4242",
        "a live lock file must not be rewritten by a contender"
    );

    // Once the holder is gone the lock can be taken over again.
    let (_store, guard) = Store::open_locked(&store_path).unwrap();
    drop(guard);
}

/// A lock whose recorded owner no longer matches the live process with that
/// pid is stale and is taken over.
#[test]
fn lock_left_by_a_dead_process_is_taken_over() {
    let dir = temp_dir("dead-owner");
    let store_path = dir.join("store.json");
    let lock_path = store_path.with_extension("lock");

    // The pid is alive but the recorded start time belongs to a different
    // process instance, so the recorded owner is gone.
    std::fs::write(&lock_path, format!("{}\n987654321\n", std::process::id())).unwrap();

    let (_store, guard) = Store::open_locked(&store_path).unwrap();
    drop(guard);
}
