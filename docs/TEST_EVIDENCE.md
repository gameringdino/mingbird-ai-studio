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
