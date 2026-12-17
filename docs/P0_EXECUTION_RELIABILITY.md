# P0 execution reliability — design and limits

This note records the native execution slice added for P0.6/P0.8. It is a working increment, not a claim of full P0 completion.

## Budgets and bounded output

- Every worker carries `timeout_ms`, `max_output_bytes`, `idle_timeout_ms`, and `repetition_threshold`.
- Output readers drain both pipes so a full pipe cannot deadlock the child, but each stream is capped at the configured byte limit. Excess output increments the truncated flag and is discarded.
- A wall-clock timeout kills the process tree. An idle timeout kills the tree when no output arrives for the configured idle window; this detects silent stalls without relying only on total runtime.
- Repetition is detected after a run by counting consecutive non-empty lines in stdout/stderr. It is recorded on the worker and receipt as an actionable signal; it does not by itself change a successful exit status.

## Process control

- Cancellation and timeouts terminate the process tree, not only the direct child, on Windows via `taskkill /PID <root> /T /F`; Unix uses `kill` for the direct child. The tree PIDs discovered before termination are retained in `terminated_tree`.
- Reader threads are detached after a kill. This prevents an orphan holding the pipe from blocking result collection; captured output is taken after a short drain window.

## Receipts and recovery

- Every attempt appends an `ExecutionReceipt` with attempt number, PID, start/end, exit code, output byte counts, truncation flags, timeout/cancel/repetition flags, and an error detail. Prior attempts remain on the worker across resume/retry.
- Resume/retry clears current output, PID, and last error but keeps the attempt history, so a retry cannot silently reuse prior stdout.
- `Core::open` reconciles workers persisted as `running`/`stopping` from a previous process. Their outcome is uncertain, so they become `interrupted`, a stale receipt is appended, and recovery explicitly does not replay them.
- External child death is observed as a normal failed attempt with a receipt; it is not treated as a successful no-op.

## Pause, single-instance locks, and lifecycle

- Individual worker pause suspends the entire process tree on Windows through `NtSuspendProcess`; resume calls `NtResumeProcess`. Pausing a queued worker removes it from the admission queue; resuming a paused queued worker requeues it. A paused running worker preserves its PID and receipt history and resumes without re-executing. Time spent paused does not count toward the wall-clock budget, and the idle clock restarts on resume, so a long pause cannot make a worker time out or look idle.
- `Core::open` takes an exclusive per-store lock keyed by process ID and creation time. A second live instance is rejected instead of racing the first; a stale lock from a dead process is reclaimed using the stored start time. This closes the prior "single application owner" assumption for local single-instance launches.
- `Core::shutdown` stops active workers, drains the manager, and saves the store. Intentional shutdown therefore cannot leave child processes running.
- `studio-cli submit --follow` and `studio-cli follow <store> <worker>` stream newly appended stdout/stderr while polling the manager, so live terminal output is observable without waiting for completion. This is read-only observation; interactive stdin injection is not exposed in the CLI/UI yet.
- `Core::write_stdin` streams bytes to a running worker through a dedicated writer thread. A Windows regression test submits a PowerShell worker that reads one line and echoes `got:<text>`; the test passes. The API is available to the UI/launcher, but no CLI/screen control is wired yet.

## Tests

`cargo test --offline --locked --manifest-path rust/Cargo.toml --workspace` covers queue/dependency capping, stop/resume identity, pause suspension/resume continuation, queued pause/resume requeue, stdin forwarding, recovery without replay, bounded output, idle timeout, repetition detection, external worker kill, stale-worker reconciliation, lock contention/reclaim, shutdown cleanup, and bounded output. See `docs/TEST_EVIDENCE.md`.

## Explicit limits

- Interactive stdin is available through `Core::write_stdin` and covered by a Windows regression test, but CLI/UI wiring remains. Workers can produce streamed output; the operator cannot yet type into a running process through the current CLI/UI slice.
- Pause suspension is implemented on Windows; Unix pause is not part of this slice (the tests are Windows-only). Process-tree kill on Unix uses the direct child path.
- Symlink/junction path checks are implemented by `WorkspacePolicy` for authorized roots and working directories, but permission inheritance, write-path policy for arbitrary file tools, and Full Access parity are not implemented by this slice.
- The lock is local per store path and assumes a single host. It does not replace a distributed lease or a cross-machine admission protocol.
- Provider disconnects, network loss, and partial side effects outside the local process boundary are not injected here.

## Independent review findings

ChatGPT's independent review found two CLI acceptance gaps that are not covered by the core integration suite:

- Resolved (streaming commit on `feature/p0-merger`; see TEST_EVIDENCE.md): incremental streaming was not proven: a PowerShell worker emitting `line0`, sleeping 2 seconds, emitting `line1`, sleeping 2 seconds, and emitting `line2` had all three lines present at the 1-second mark. The earlier manual `line0`–`line4` check established eventual output only, not real-time delivery.
- Resolved in 9e75f73 (see TEST_EVIDENCE.md): CLI exit-code propagation was not implemented: `studio-cli submit <store> <turn> fail cmd /C exit 3 --follow` exited `0` for a worker that exited `3`. The shared `follow_worker` helper returns success for terminal failed/canceled/interrupted/stopped workers; `follow` shares that path.

These are open CLI acceptance blockers. They do not indicate a failure of the core execution engine or its 16/16 tests.
