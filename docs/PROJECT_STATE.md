# Project state
Repository foundation only. All P0–P11 phases require reconciliation with actual existing projects. No code migration, implementation, testing or deployment verified here. Next: inventory both projects, active workers, source and installed versions, prior roadmaps, test evidence, sensitive files and rollback paths. Preserve concurrent work.

## Foundation and M0 progress
- User-supplied master roadmap P0–P11 committed verbatim; P8 Android, P9 functional acceptance, P10 Slint UI. Twelve phase issues created and aligned.
- Existing Rust workspace located under MiniMax Studio Next (studio-core, studio-cli, studio-ui). Mingbird Windows Phase7 source located. Neither candidate source root had Git metadata.
- Isolated local candidate at `C:\AI\Projects\Mingbird-AI-Studio-Merger`. 15 Rust files, 72 Mingbird reference Python modules, 41 focused MiniMax reference modules/tests staged using explicit source categories, SHA-256 and initial credential-pattern screening. No source uploaded, no original apps or data changed.
- M0 remains open: audit active versions, source/licensing/secret provenance, full behavioral parity and migration; implement reuse rather than blindly combine two runtimes.

## P0 execution reliability slice (2026-12-17)
- Added per-worker output caps, idle/stall timeout, wall-clock timeout, repetition detection, process-tree inspection/termination, persistent `ExecutionReceipt` history, and stale `running` reconciliation on `Core::open`.
- Resume/retry now clears stale stdout/stderr/PID/last error while retaining prior attempts and receipts. `studio-cli` exposes `retry`.
- Added Windows process-tree pause/resume (`NtSuspendProcess`/`NtResumeProcess`), queued pause/resume requeue, single-store PID+start-time lock with stale reclaim, and `Core::shutdown` that stops/drains active workers.
- Added `RecoveryReport` and CLI `recover-all`/`shutdown`; `studio-cli follow` and `submit --follow` provide a polling/streaming path, but independent review found incremental delivery and exit-code propagation failures, so CLI streaming/exit acceptance is not complete.
- Added `Core::write_stdin` with a dedicated stdin writer thread; a Windows regression test proves a running PowerShell worker receives `hello\n` and returns `got:hello`. UI/CLI wiring for this API is still pending.
- Verified with the full workspace test suite: 16/16 core integration tests pass; CLI/Slint crates compile; strict Clippy and formatting pass. See `docs/TEST_EVIDENCE.md` and `docs/P0_EXECUTION_RELIABILITY.md`.
- Still open for P0: Full Access side-by-side parity, UI/CLI wiring for `write_stdin`, CLI incremental streaming, CLI exit-code propagation, permission/path/write-tool parity, provider/network fault injection, native Windows/Slint UI acceptance, and the remaining P0.1–P0.5/P0.7 inventory/architecture work. This slice does not mark P0 complete.

## P0 upload batch inventory (11 files; refreshed 2026-12-17)

Status relative to `1fea90b` after the documentation corrections:

- `M docs/P0_EXECUTION_RELIABILITY.md`
- `M docs/PROJECT_STATE.md`
- `M docs/TEST_EVIDENCE.md`
- `M rust/crates/studio-cli/src/main.rs`
- `M rust/crates/studio-core/src/execution.rs`
- `M rust/crates/studio-core/src/lib.rs`
- `M rust/crates/studio-core/src/manager.rs`
- `M rust/crates/studio-core/src/model.rs`
- `A rust/crates/studio-core/src/security.rs`
- `M rust/crates/studio-core/src/store.rs`
- `M rust/crates/studio-core/tests/core.rs`
