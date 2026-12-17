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

## Tests

`cargo test --offline --locked --manifest-path rust/Cargo.toml --workspace` covers queue/dependency capping, stop/resume identity, recovery without replay, bounded output, idle timeout, repetition detection, external worker kill, and stale-worker reconciliation. See `docs/TEST_EVIDENCE.md`.

## Explicit limits

- No interactive stdout streaming callback yet; output is bounded and retained, but the current UI/CLI still polls at completion.
- Pause is not implemented as process suspension; stop/resume is the available lifecycle control.
- Symlink/junction path checks, permission inheritance, and Full Access parity are not implemented by this slice.
- Stale reconciliation assumes a single application owner. It cannot distinguish a legitimate second instance from a crashed predecessor without a lock/heartbeat protocol (P0.7).
- Provider disconnects, network loss, and partial side effects outside the local process boundary are not injected here.
