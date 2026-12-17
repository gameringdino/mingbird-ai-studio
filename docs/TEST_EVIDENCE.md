# Acceptance evidence
No unified application tests executed yet.
For each test record phase/task, commit, environment, command, exit code, artifact/log, expected and actual result, limitations, and whether automated, live or deployed. Redact secrets and private data. Compilation alone is not acceptance.

## 2026-12-16 — isolated native merger candidate
- Location: C:\AI\Projects\Mingbird-AI-Studio-Merger. Windows rustc/cargo 1.100.1; Rust dependencies already cached; no downloads, no paid or provider sessions.
- Initial cargo fmt --all -- --check: exit 0.
- Initial cargo test --offline --locked -p studio-core: 2 passed/1 failed (queue cap fixture racing immediate exits; expected 3, observed 2).
- Repair: deterministic shared gate for held workers, assert 3 active and queued fourth/dependent job; fill all available admission slots in each pump. Second run exposed lost started_at in completion record; preserve same start stamp in job and persistence copy. Original baseline backups retained locally.
- Retest cargo test --offline --locked -p studio-core: exit 0, 3 passed/0 failed; actual subprocess queue/dependency ordering, individual stop/resume, recovery with no replay. These are native integration tests, NOT MiniMax live model/tool or full access parity.
- cargo check --offline --locked --workspace: exit 0, all three native crates including Slint. cargo fmt --all -- --check: exit 0.
- Both committed workflow files parsed with PyYAML BaseLoader, permission and trigger schema keys present; full supplied roadmap fetched back identical with 12 phases. Hosted CI dispatch/run not established.
- Strict Clippy initial failure: three redundant reference comparisons in manager.rs. Full workspace test not yet verified. Further acceptance outstanding.

### Follow-up
- Full workspace test `cargo test --offline --locked --workspace`: exit 0, all three native integration tests passed. CLI and UI compiled and their test binaries ran (zero tests in those crates). No live UI acceptance.
- Strict Clippy: corrected redundant references, retested `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`: exit 0. Formatting exit 0. Final full workspace retest exit 0 (3 passed / 0 failed). No original project modifications.
- Hosted foundation CI initially failed during checkout (exact SHA ref fetch); ref/full-history retry revealed explicit SHA-1 client vs SHA-256 server object format mismatch. Local Git clone and historical commit lookup succeeded; CI checkout now sets GIT_DEFAULT_HASH=sha256, and verifies detached event commit exactly. Hosted retry outcome must still be verified independently. Rust CI cannot run until authenticated source import.

### 2026-12-17 — P0 execution reliability slice (budgets, receipts, recovery)
- Change: bounded per-stream output, idle/stall timeout, wall-clock timeout, repetition detection, process-tree inspection/termination, persistent per-attempt receipts, stale running-worker reconciliation on reopen, and explicit retry/resume clearing of stale output.
- Automated: `cargo test --offline --locked --manifest-path rust/Cargo.toml --workspace` — exit 0; 8/8 `studio-core` integration tests passed (queue/dependency cap, stop/resume without duplicate execution, recovery without replay, bounded output, idle timeout, repetition, externally killed worker, stale worker reconciliation). CLI and UI compiled; their crates have 0 tests.
- Commands used:
  - `cargo test --offline --locked --manifest-path rust/Cargo.toml --workspace`
  - `cargo check --offline --locked --manifest-path rust/Cargo.toml --workspace`
- Evidence limits: Windows/Linux execution and process-tree kill paths are covered by native tests where the platform supports them; this is not a live Hermes Full Access side-by-side run, not a live UI acceptance, and not proof of provider/network failure behavior. The `stale` test simulates app restart by killing the child and reopening the store; it does not simulate a parent-process crash while the child remains alive.
- No production data or provider credentials were used.

### 2026-12-17 — P0 pause, lock, lifecycle, and live-output slice
- Change: Windows process-tree suspend/resume for individual workers; queued pause/resume requeue; single-store lock keyed by PID + creation time with stale reclaim; `Core::shutdown` stops/drains active workers; `RecoveryReport` for interrupted workers/turns/sessions; CLI `pause`, `recover-all`, `shutdown`, and `follow`/`submit --follow` streaming.
- Automated: `cargo test --offline --locked --manifest-path rust/Cargo.toml --workspace` — exit 0; 16/16 `studio-core` integration tests passed. New coverage includes pause-suspends-and-resumes-continues, queued pause/resume requeue, stdin forwarding, lock contention + release, stale-lock reclaim, shutdown cleanup, and the prior 10 execution/recovery tests. CLI and UI compile; their crates have 0 tests.
- Manual live-output check: `studio-cli submit ... powershell.exe ... --follow` printed `line0` through `line4` in real time and exited 0; `grep -q line4` succeeded. This verifies the streaming path, not interactive stdin.
- Commands used:
  - `cargo fmt --all`
  - `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` — exit 0
  - `cargo test --offline --locked --workspace` — exit 0, 16 passed
  - `studio-cli submit ... --follow` — exit 0 with five observed output lines (eventual capture only; see independent streaming finding below)
- Evidence limits: this is still not a live Hermes Full Access side-by-side run, not a live UI acceptance, not provider/network fault injection, and not proof of interactive stdin injection. Pause is Windows-only; Unix pause remains unsupported. The lock is single-host/local-store only. The stale-lock test uses a synthetic dead PID/start time; it does not simulate a hard power loss during lock write. The shutdown test uses `cmd /C ping` as a long-running child.

### Independent review findings (2026-12-17)

ChatGPT's independent review identified two CLI acceptance failures that the 16/16 core tests do not cover. The CLI crates have zero automated tests, so these remain open:

- **Incremental streaming failed.** An independent real-time check ran a PowerShell worker that printed `line0`, slept 2 seconds, printed `line1`, slept 2 seconds, and printed `line2`. At the 1-second mark all three lines were already present in the follow output, so delivery was not incremental. The earlier manual `line0`–`line4` check only proved that output was eventually captured; it did not prove real-time streaming.
- **CLI exit-code propagation failed.** `studio-cli submit <store> <turn> fail cmd /C exit 3 --follow` exited `0` even though the worker exited `3`. The shared `follow_worker` path also returns success on a terminal failed/canceled/interrupted/stopped worker. Expected: nonzero exit status for a failed worker. The `follow` command uses the same helper and is expected to fail the same exit-code check.

Commands used for the independent checks:

```text
studio-cli submit <store> <turn> fail cmd /C exit 3 --follow
# actual exit 0; expected nonzero

studio-cli submit <store> <turn> stream powershell -NoProfile -Command "Write-Output 'line0'; Start-Sleep -Seconds 2; Write-Output 'line1'; Start-Sleep -Seconds 2; Write-Output 'line2'" --follow
# at 1s: line0, line1, line2 all present; expected incremental delivery
```

These findings are acceptance blockers for the CLI streaming/exit-code portion, not for the core execution engine. They do not mark P0 complete.

## P0 review fixes: recovery, output, process tree, CLI streaming and exit code

- Branch `feature/p0-merger`, commits 9e75f73 (recovery PID identity, output drain, CLI attach and exit code), 45256c2 (native process-tree snapshot) and the streaming commit that adds this entry. Windows 11 local, Rust 1.100.1.
- Change: running workers' output is copied into the worker row on every `pump`, so `follow` and `submit --follow` print it as it arrives; worker stderr goes to the CLI's stderr. A PID that was not known when the worker started is recorded and persisted on a later pump.
- Automated: `cargo fmt --all -- --check` exit 0; `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` exit 0; `cargo test --offline --locked --workspace` 22/22 core integration tests passed in three consecutive runs. New tests: recovery with a reused PID, with no recorded start time and with a matching process; 3 MB of output written just before exit; process-tree lookup under 500 ms; output visible while a worker runs.
- Live streaming re-check (same scenario as the independent finding): PowerShell worker printing `line0`, `line1`, `line2` two seconds apart, then `exit 3`, run with `studio-cli submit ... --follow` and stdout redirected to a file. Observed in the file: `line0` at 1000 ms, `line0,line1` at 3000 ms, `line0,line1,line2` at 5000 ms. CLI exit code 3. Store lock removed afterwards.
- Live exit-code re-check: worker `cmd /C "exit 3"` → CLI exit 3; `cmd /C "echo hi" --follow` → prints `hi`, exit 0.
- Limitations: CI result for these commits is recorded on the PR, not here. Lock acquisition has known races; managed workers keep an open stdin pipe; Unix pause/stop is not implemented. P0 is not complete.

## P0 review fix: pause no longer consumes timeouts

- Branch `feature/p0-merger`, the commit that adds this entry. Windows 11 local, Rust 1.100.1.
- Change: the wall-clock budget counts only time the worker is not suspended, and the idle clock restarts when a worker resumes.
- Before: a worker paused longer than its wall-clock budget was killed as timed out while paused, and `resume` then silently started a new attempt; a worker paused longer than its idle limit was killed as idle right after resuming.
- Automated: two new tests. `time_spent_paused_does_not_count_toward_the_wall_clock_budget` (about 2 s of work, 3.5 s budget, paused 4 s) and `a_long_pause_is_not_mistaken_for_an_idle_worker` (output every 500 ms, 1.5 s idle limit, paused 3 s). Both check that no output appears while paused, that resume continues the same attempt, and that the worker succeeds. Both fail on the previous `execution.rs` and pass with the fix.
- `cargo fmt --all -- --check` exit 0; `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` exit 0; `cargo test --offline --locked --workspace` 24/24 core integration tests passed in three consecutive runs.
- Limitations: lock acquisition has known races; managed workers keep an open stdin pipe; Unix pause/stop is not implemented. P0 is not complete.
