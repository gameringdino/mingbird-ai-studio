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
- Verified with the full workspace test suite: 8/8 core integration tests pass; CLI/Slint crates compile. See `docs/TEST_EVIDENCE.md` and `docs/P0_EXECUTION_RELIABILITY.md`.
- Still open for P0: Full Access side-by-side parity, permission/path/symlink safeguards, interactive output/steering, pause suspension, application-lifecycle orphan prevention, provider/network fault injection, and the remaining P0.1–P0.5/P0.7 inventory/architecture work. This slice does not mark P0 complete.
