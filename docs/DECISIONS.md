# Architecture decisions
- ADR-001: Unified local-first Mingbird AI Studio, standalone and not an OpenCode integration. Preserve old apps until parity.
- ADR-002: Native Rust workspace, Slint desktop UI. Temporary legacy adapters must have a removal gate; training may use isolated Python ecosystem tools.
- ADR-003: Model-agnostic adapter layer, PolyStrata first-class, Hugging Face explorer and Unsloth workflows; no provider hardcoding or cloud-to-local GPU coupling.
- ADR-004: Durable workspace/thread/task state plus explicit receipt-based execution recovery. Global cap of three active subagents.
- ADR-005: Authorize non-destructive full access while enforcing destructive workspace boundary and approved exceptions across subprocesses and paths. No browser exec for ordinary coding tools.
- ADR-006: P10 is native UI redesign, with functional inspiration from Hermes but an original visual design.
- ADR-007: Private repository; no secrets, private state, raw evidence, weights, private datasets or unauthorized release. Audit selected source before import.
- ADR-008: CI tests synthetic behavior; Windows hardware/live provider tests need separate receipts. Track measured prefill, generation, tool-resume and recall independently.
- ADR-009: Every legacy module gets exactly one disposition in `docs/MERGER_INVENTORY.md`: Port (reimplement in Rust, legacy module as spec), Adapter (keep external tool behind a bounded subprocess), Replace (UI/platform glue), Merge (duplicate of another module or native code) or Fixture (convert to Rust test or acceptance receipt). Legacy code is never imported as-is; a module is retired only after its native replacement passes its parity fixture.
