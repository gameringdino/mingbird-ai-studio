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

### 2026-12-17/18 — P0.1 merger inventory (issue #13)

- Task: issue #13, P0.1 merger inventory. Branch `feature/p0.1-inventory`, worktree `C:\AI\Projects\Mingbird-AI-Studio-Merger\p01-inventory`, based on `origin/feature/p0-merger` at `77ee7d0`. Commits `33b9e67`, `de9cea2`, `4cc09ff`, `5302e5c`, `b294b3c`, `edb1cf5`, `24797ce`, `49096b6`, `719e8a0`, `9be55d4`, `eeca061`, `13f6a35`, and the commit that adds this entry. Local commits only: nothing pushed, merged, commented on an issue, or closed.
- Environment: Windows 11 local; `cargo 1.100.0 (3acc79c0c 2026-11-05)`; Python 3.12; Rust dependencies cached (one network fetch was needed for `cargo metadata` to resolve crates that were not in the local registry cache); no provider or paid sessions; no production data; no live application was started, modified or queried.
- Implemented (documentation and tooling only; **no native feature code changed** — the only change under `rust/` is the `license = "MIT OR Apache-2.0"` line added to the three crate manifests in `24797ce`): the legacy baseline, the bridge import map, the license and secret audit, the audit tool `tools/p01_audit.py`, the unified implementation plan, the backup and rollback paths, the CI parity baseline, the refreshed handoff, and the relicense to MIT OR Apache-2.0.
- Automated:
  - `cargo fmt --all -- --check` — exit 0.
  - `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` — exit 0, 54.41s.
  - `cargo test --offline --locked --workspace` — exit 0; 28 passed, 0 failed (24 `studio-core` integration tests, 4 `lock-race` tests, 0 in each of the CLI and UI crates, 0 doc-tests). The `ERROR: The process with PID … could not be terminated` lines in the output are `taskkill` output from tearing down workers that had already exited; the binaries report `test result: ok` and the command exits 0.
  - `python tools/p01_audit.py bridge` — 90 dispatched operations, 76 local imports, 0 missing on disk.
  - `python tools/p01_audit.py drift` — Mingbird 72/72 staged copies byte-identical to live; MiniMax 2/41 identical, 39 drifted.
  - `python tools/p01_audit.py secrets` — 156 files scanned (43 in the repository working tree, 113 in the staged reference copies), 0 real hits, 11/11 rules self-tested as firing. Build, cache and version-control output is excluded from the scan.
  - `python tools/p01_audit.py licenses` — 556 packages, 3 workspace members, 553 registry dependencies, 553 with a license expression, 0 missing both a license and a license file; the only copyleft cluster is the 14-crate Slint family plus `r-efi`.
- Live: **none.** No live application acceptance was performed in this task, and none is claimed.
- Deployed: **none.** Nothing was deployed and nothing went live.
- Expected vs actual: expected the live bridge to still dispatch 86 operations and to have 9 CLI-rooted modules; actual was 90 operations (four are selected by tuple membership, `op in (...)`, not equality) and 10 CLI-rooted modules. Both were corrected in `4cc09ff` after Claude's independent review. Expected the license tool to run; actual was two defects (platform-default decoding of `cargo metadata`, and reading the metadata file after its temporary directory was removed) plus a placeholder misclassified as a real match, all fixed in `edb1cf5` and verified by running the tool.
- Artifacts: `docs/LEGACY_BASELINE.md`, `docs/MINIMAX_BRIDGE_IMPORTS.md`, `docs/LICENSE_SECRET_AUDIT.md`, `docs/DEPENDENCY_LICENSES.json`, `docs/IMPLEMENTATION_PLAN.md`, `docs/BACKUP_ROLLBACK.md`, `docs/CI_PARITY_BASELINE.md`, `docs/HANDOFF.md`, `tools/p01_audit.py`, `LICENSE-MIT`, `LICENSE-APACHE`, and ADRs 010 and 011 in `docs/DECISIONS.md`.
- Limitations: every legacy claim is a **static** claim, read with `ast` only; no legacy module was imported or executed and no legacy code was run against live state, so no runtime or behavioural parity is claimed. The 39 drifted MiniMax contracts still describe an older source and are re-confirmed when their phase starts. The 39-module CLI surface is mapped but that application is not pulled into the merger scope. The CLI and UI crates still have zero automated tests, there is no live UI acceptance, and there is no Hermes Full Access side-by-side parity. The license tool needs one network fetch when the registry cache is cold. Vulnerability scanning is not covered. The relicense was made only after confirming that no file in the tracked tree is third-party GPL code.
- The merger work is **not** a claim that the merger is complete. P0.2 is the next phase and nothing blocks starting it.

### 2026-12-18 — live baseline refresh (MiniMax 1.0.60) and the pairing design

- Task: re-measure the P0.1 inventory against the live application after the 1.0.60 release, and record the phone-pairing design the new app's mobile phase must keep. Branch `feature/p0.1-inventory`, worktree `C:\AI\Projects\Mingbird-AI-Studio-Merger\p01-inventory`. Local commits only: nothing pushed, merged, commented on an issue, or closed.
- Change (documentation only; **no native feature code changed**): the live version, installed release, provenance chain, live module count, bridge digest, bridge size and bridge class shape in `docs/LEGACY_BASELINE.md` and `docs/MINIMAX_BRIDGE_IMPORTS.md`; the bridge import map gains one module (`paired_phone`, 312 lines); `docs/IMPLEMENTATION_PLAN.md` gains the pairing design (7.3) and its module counts move from 194 to 195.
- Automated:
  - `python tools/p01_audit.py bridge` — 90 dispatched operations, **76** local imports (was 75), 0 missing on disk.
  - `python tools/p01_audit.py drift` — Mingbird 72/72 staged copies byte-identical to live; MiniMax 2/41 identical, 39 drifted — the same 39 names as on 2026-12-17.
  - `python tools/p01_audit.py secrets` — 156 files scanned (43 in the repository working tree, 113 in the staged reference copies), 0 real hits, 11/11 rules self-tested as firing.
  - `cargo fmt --all -- --check` — exit 0.
  - `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` — exit 0.
  - `cargo test --offline --locked --workspace` — **exit 101**; 21 passed, **3 failed** in `studio-core --test core` (see the open defect below). The CLI and UI crates have 0 tests.
  - `cargo test --offline --locked -p studio-core --test core -- --test-threads=1` — exit 0; **24 passed, 0 failed**, in 60.74s.
- Open defect (pre-existing, not introduced here): the process-identity tests fail under the default parallel test threads, and the failing subset changes between runs — 3 of them in the full workspace run (`externally_killed_worker_records_a_terminal_attempt`, `stale_running_worker_is_reconciled_without_replay`, `recovery_leaves_a_pid_without_recorded_identity_running`) and 4 in the core-binary run (the two above plus `recovery_terminates_the_recorded_process_when_identity_matches` and `recovery_does_not_kill_a_process_that_reused_the_recorded_pid`). Every failure lands on the same two assertions — `crates\studio-core\tests\core.rs:307` and `:815` — where the worker's pid and pid start time are expected to have been recorded within 500 ms or 2 s of the spawn. Serialized, the same 24 tests pass. The failing set is timing-sensitive under parallel load, not a code change: this task modified no Rust file. Reported to Claude for triage and **not** fixed here, because this issue is an inventory and the Rust tree belongs to `origin/feature/p0-merger`.
- **Resolved in the same branch** (`98f7529` then `a18afac`, both local, reviewed by Claude before any push). Root cause: the tests read the worker row without pumping, and the manager records a late pid only inside a pump, so the tests passed only when the spawn outran nothing. The waits are now condition-based — poll until the row carries what the test needs, pumping each round, with a 30 s deadline; no assertion weakened, no test skipped. The one remaining failure, `idle_timeout_is_an_actionable_execution_failure`, was measuring PowerShell's cold .NET startup inside its own 3 s window (12.55 s cold against 0.83 s warm); its fixture is now the same silent `cmd /C ping -n 30 127.0.0.1 >nul` worker the sibling tests use, with the assertion unchanged at under 3 s. Receipts from this worktree by full path: `cargo fmt --all -- --check` exit 0; `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` exit 0; `cargo test --offline --locked --workspace` passes **five consecutive times in a row** with the default parallel threads, the first run of the batch included, which is the one that used to fail.
- Live: **none.** No live application was started, queried or modified. The live tree was read with AST-only static reads, and the installed release directory was listed.
- Expected vs actual: expected the live bridge to be unchanged at 75 imports and 1007 lines; actual was 76 imports, 1023 lines, a changed digest and a new `resume_phone` method, because 1.0.60 added the scan-once pairing feature. The 90 dispatched operations and the 39 drifted contracts were unchanged.
- Limitations: the live 1.0.60 tree is the current reference, not the source the staged copies were taken from, so the drifted-contract list stays open. No native implementation of the pairing design exists yet — it is recorded as a behavioural reference for P8.3. The parallel-test flakiness described above is now resolved in this branch (`98f7529`, `a18afac`); the phone-side Java of the two built parity slices is edited but **not built** — this machine has no Gradle and no Android SDK — so it stays unverified on a device.
