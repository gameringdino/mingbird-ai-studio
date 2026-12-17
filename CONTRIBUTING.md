# Development workflow
Use main for accepted baseline, develop for integration, and feature/<phase>-<task> or fix/<issue>-<task> branches. Branch from develop; open a PR into develop; release via reviewed PR to main. Do not force push, delete historical source or publish private material. Keep existing legacy apps runnable and changes isolated.
 
Before a PR: read AGENTS.md and docs/ROADMAP.md; link a phase issue; audit the current source and contracts; write regression tests; run Rust formatting, clippy and tests using the correct workspace; distinguish mocked versus actual live/hardware evidence. Record evidence, migration, security and rollback considerations in the PR. Report unsupported capabilities openly. Do not submit credentials, runtime databases, model weights, private prompts or logs. Run paid/live services only with explicit authorization.
 
CI is for reproducible synthetic tests; actual GPU, local models, paid providers and Android device checks must be separately verified. CI success is not live acceptance.
