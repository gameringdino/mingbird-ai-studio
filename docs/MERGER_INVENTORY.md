# P0.1 component map — legacy modules to native services

Issue: #13 (P0.1 — Merger inventory). Roadmap: [P0.1](ROADMAP.md#p01--merger-inventory).

This map covers every legacy module staged as a local reference copy: 72 Mingbird
Windows modules and 41 selected MiniMax Studio Next modules. Each module is
mapped to the native Rust service that will own its behavior, its roadmap phase,
and what exists natively today. It was built from the modules' own docstrings,
public symbols and imports (AST only; no legacy code was run). No legacy code,
runtime state, logs or private paths are included here.

**Not covered by this document** (still open on #13): the release license and
secret audit, and the backup/rollback and handoff procedure. The two items
that were open here have moved:

- Confirming the active legacy versions and exact behavioural contracts is now
  recorded in [`docs/LEGACY_BASELINE.md`](LEGACY_BASELINE.md).
- The MiniMax modules that the bridge imports but that were never staged are
  now mapped in [`docs/MINIMAX_BRIDGE_IMPORTS.md`](MINIMAX_BRIDGE_IMPORTS.md).
  The 67-module list quoted in section "Missing functionality" below was
  derived from a 708-line bridge; the live bridge is 1023 lines and its import
  set changed. **That list is superseded — treat it as a historical record,
  not as the current contract.**

## Dispositions

| Disposition | Meaning | Count |
|---|---|---|
| Port | Reimplement in Rust. The legacy module and its tests are the behavioral spec, not code to copy. | 67 |
| Adapter | Keep the external tool (Blender, Unity, Unreal, Kokoro, FFmpeg, Unsloth, llama.cpp). A native service drives it as a bounded subprocess with receipts (ADR-002). | 12 |
| Replace | Platform or UI glue with no native counterpart to port: PyQt UI becomes Slint (P10), KDE Wallet becomes the Windows credential store, runtime pinning goes away. The user-visible behavior is still required. | 12 |
| Merge | Duplicates another module or code that already exists natively; fold into one implementation. | 5 |
| Fixture | Tests, live smoke tests and release gates. Convert to Rust integration tests or acceptance receipts (ADR-008); do not port. | 17 |

Native status: **Exists** = on `develop`; **PR #110** = implemented in the open P0
PR, not yet on `develop`; **Partial** = some behavior exists natively, the rest is
missing; **Missing** = nothing native yet; **n/a** = fixtures and glue.

| Native status | Count |
|---|---|
| PR #110 | 2 |
| Partial | 24 |
| Missing | 70 |
| n/a | 17 |

No module is fully covered by `develop` today.

## Duplicated components

Where both applications (or the native core) implement the same capability. Each
cluster becomes one native implementation; the legacy modules together are its spec.

| Capability | Mingbird | MiniMax | Native today | Target |
|---|---|---|---|---|
| Worker execution and lifecycle | `worker`, `phase2`, `controller` | `cancel_runtime`, `worker_assignment`, worker `*_runtime` pins | `execution`, `manager` (queue of 3, dependencies, stop/resume; pause in PR #110) | Worker management, P0.4 |
| Interrupted-turn recovery | `resume_reconciliation` | `crash_recovery`, `timeout_recovery`, `worker_batch` / `worker_context` / `worker_independent` | `recover_active`, `recover_session` (no replay; **the chat never locks** — the legacy blocked state is not carried over, IMPLEMENTATION_PLAN 7.4) | Recovery, P0.5 |
| Single-instance locking and admission | `portable_lock` | `admission_broker`, `admission_preflight`, `execution_gate` | Store lock (PR #110) | Application lifecycle, P0.7; model admission, P3.11 |
| Command approval and sandboxing | `native_sandbox`, `sandbox`, `permission_panel` | `approved_shell`, `development_shell_v3`, `workspace_file_delete` | `WorkspacePolicy` path checks (PR #110) | Permissions, P0.3 |
| Execution budgets | — | `execution_budget_runtime` | Output, wall-clock and idle budgets (PR #110) | Execution, P0.6 |
| Conversations and continuation | `chat_sessions`, `chat_archive` | `first_turn_native`, `continuation_capsule` | Sessions and turns in the store | Conversations, P1.2 |
| Context sizing and usage | `context_budget`, `local_tokenization` | `context_capacity`, `context_usage`, `efficiency_policy`, `large_context_runtime` | — | Context, P5.1/P5.3 |
| Providers, quotas and routing | `providers`, `provider_limits`, `beaver_training_advisor` | `beaver_provider`, `beaver_routing` | — | Providers, P3.1/P3.12 |
| Metrics and efficiency | `runtime_metrics` | `efficiency_analytics` | — | Diagnostics, P5.10 |
| Application hub | `controller` (1,119 lines) | `bridge` (708 lines) | `Core` facade | Typed services, P0.2 |
| Release gates | `release_readiness` | worker `*_runtime` release pins | — | Acceptance suite, P9/P11 |

Duplicates inside one application: `worker_batch`, `worker_context` and
`worker_independent` share one API; `full_e2e` / `full_e2e_final_profiles` and
`moe_live_smoke` / `moe_sse_smoke` are near-identical fixtures; `voice_scene` and
`neural_voice_scene` overlap.

## Reusable implementations

Port these first; they already state contracts the native core needs:

- **P0.3 Full Access:** `approved_shell` (exact-command approval, Windows Job Object
  cleanup), `native_sandbox` (ACL grants, loopback exemption),
  `development_shell_v3`, `workspace_file_delete`.
- **P0.4/P0.5 workers and recovery:** `phase2` (bounded DAG dispatch and reviewable
  merges), `crash_recovery` and `resume_reconciliation` (no-replay recovery of
  unfinished tool calls), `timeout_recovery`, `worker_assignment`, `cancel_runtime`.
- **P0.7 lifecycle:** `admission_broker`.
- **Storage:** `task_journal` (SQLite journal with approvals). The native store is a
  single JSON file; moving to the journal's model is a P1.3 decision.
- **Fixtures to convert first:** `test_worker_isolation_148_live`,
  `test_worker_coordination_149_live`, `test_timeout_recovery`,
  `test_shutdown_prepare`, `test_native_full_access_146`, `live_permission_e2e`.

## Missing functionality

Native services from the P0.2 list with nothing native yet: permission enforcement
beyond path checks, project management, roadmap engine, provider integration, tool
management (including MCP and skills), memory, context, training, and remote
services. Every module marked **Missing** above falls into one of these.

The MiniMax `bridge` imports 67 further MiniMax modules that are not staged
as reference copies, so their behavior is not mapped here. They must be staged and
mapped before the bridge's operation list can be treated as the complete IPC
contract:

`active_steering_runtime`, `active_worker_steering`, `adaptive_continuity`, `advanced_efficiency`, `agent_team_summary`, `agent_team_view`, `android_test_candidate`, `chief_admission_queue`, `chief_steering`, `chief_steering_runtime`, `context_runner`, `context_tax`, `development_command_catalog_v3`, `development_shell_v2`, `development_workspace`, `efficiency_evidence`, `efficient_development_runtime`, `focused_runtime`, `launch_integrity`, `local_source_map`, `managed_admission`, `managed_migration`, `managed_schedules`, `managed_team`, `management`, `mcp_discovery_hints`, `milestone_evidence`, `mobile_pairing`, `native_change_evidence`, `native_full_access`, `native_independent_receipt`, `native_lane`, `native_terminal`, `native_worker_batch_runtime`, `native_worker_context_runtime`, `native_worker_independent_runtime`, `native_worker_receipt`, `native_worker_shell_entry`, `native_worker_shell_runtime`, `ordered_timeline`, `parent_resume`, `phase2_capabilities`, `phase4_context`, `project_continuity`, `project_efficiency_notes`, `provider_failover`, `ptc_context`, `ptc_extended`, `quota_observations`, `quota_status`, `recovered_worker_controls`, `recovered_worker_shell_runtime`, `review_controller`, `run_limits`, `shell_approval_queue`, `shell_diagnostics`, `shell_runtime_v3`, `snapshot_delta`, `space_browser`, `terminated_orphan_recovery`, `terminated_recovery`, `thinking_view`, `turn_changes`, `web_runtime`, `worker_controls`, `worker_delivery_recovery`, `worker_recovery`.

## Mingbird Windows modules (72)

| Module | Purpose | Disposition | Native target | Phase | Native status | Overlaps |
|---|---|---|---|---|---|---|
| `__init__` | Package marker for the Linux standalone app | Replace | — | — | n/a |  |
| `agent_memory` | Opt-in retrieval snapshots for coding agents | Port | Memory | P5.2 | Missing | project_memory |
| `agent_stagnation` | Detects tool-denial loops in an agent task | Port | Worker management | P4.3 | Partial | native repetition detection |
| `animated_scene` | Procedural Blender animation rendered to MP4 | Adapter | Creative tools (Blender) | P7.4 | Missing | blender_scene_edit |
| `audit_all` | Bounded source and UI audit script | Fixture | Acceptance suite | P9.1 | n/a |  |
| `automation_lab` | Read-only local audit automation | Port | Tools | P4.6 | Missing |  |
| `beaver_training_advisor` | BeaverNet training advice (no remote training) | Port | Training | P6.1 | Missing | beaver_provider |
| `blender_scene_edit` | Blender edit, render, export and re-import | Adapter | Creative tools (Blender) | P7.4 | Missing | animated_scene |
| `chat_archive` | Versioned per-session chat memory and compaction | Port | Conversations | P1.2, P5.3 | Missing | chat_sessions, continuation_capsule |
| `chat_sessions` | Persistent conversation history | Port | Conversations | P1.2 | Partial | native sessions/turns, first_turn_native |
| `cloud_coding` | Cloud coding with source-transfer and patch approvals | Port | Providers + Permissions | P3.1, P0.3 | Missing | cloud_tool_agent |
| `cloud_coding_ui` | Qt controls for the cloud coder | Replace | Slint UI | P10 | Missing |  |
| `cloud_tool_agent` | Cloud coding-agent tool conversation | Port | Providers + Tools | P4.3 | Missing | cloud_coding |
| `context_budget` | Context budgeting with visible retrieval truncation | Port | Context | P5.3 | Missing | context_capacity, context_usage |
| `controller` | Main model and agent-task controller (1,119 lines) | Port | Application services (split up) | P0.2 | Partial | bridge, native manager |
| `core` | Model service and task store backend | Port | Storage + model lifecycle | P1.3, P3.11 | Partial | native store, task_journal |
| `creative_export` | Immutable ZIP deliverables for creative projects | Port | Projects | P7.1 | Missing |  |
| `dataset_engine` | CSV/JSONL dataset validation and export | Port | Training | P6.3, P6.4 | Missing |  |
| `document_engine` | Local DOCX and PDF production | Adapter | Tools (document worker) | P4.6 | Missing | document_worker |
| `document_worker` | Isolated DOCX/PDF worker process | Adapter | Tools (document worker) | P4.6 | Missing | document_engine |
| `engine_backends` | Optional local inference engines (Vulkan, HIP) | Adapter | Providers (local inference) | P3.2 | Missing |  |
| `feature_pages` | Qt feature pages (2,532 lines); also the feature checklist | Replace | Slint UI | P10 | Missing | gui |
| `full_e2e` | Live end-to-end test: own model → task → gate | Fixture | Acceptance suite | P9.3 | n/a | full_e2e_final_profiles |
| `full_e2e_final_profiles` | Same end-to-end test with final profiles | Fixture | Acceptance suite | P9.3 | n/a | full_e2e |
| `game_lab` | Sprite-in-3D game asset project generator | Port | Game workflows | P7.5 | Missing |  |
| `gui` | PyQt6 main window | Replace | Slint UI | P10 | Partial | feature_pages |
| `language_catalog_evidence` | Evidence lookup for the language catalog | Port | Tools | P4.6 | Missing | language_profiles |
| `language_profiles` | Coding-language catalog and offline test commands | Port | Tools | P4.6 | Missing |  |
| `language_projects` | Multi-language projects with owner acceptance | Port | Projects | P1.1 | Missing | project_tasks |
| `live_permission_e2e` | Live acceptance: real agent + permission broker | Fixture | Acceptance suite | P0.3 | n/a | test_native_full_access_146 |
| `local_media` | Offline media artifacts via Pillow/FFmpeg | Adapter | Creative tools (FFmpeg) | P7 | Missing |  |
| `local_tokenization` | llama.cpp chat-template token preflight | Port | Context | P5.1 | Missing | context_usage |
| `mcp_local_utils` | Minimal local MCP stdio server | Port | Tools (MCP) | P4.5 | Missing | mcp_task_tools |
| `mcp_task_tools` | Task-owned MCP tool adapter | Port | Tools (MCP) | P4.5 | Missing | mcp_local_utils |
| `model_catalog` | GGUF metadata and hardware inventory | Port | Providers (model library) | P3.8, P3.9 | Missing |  |
| `moe_live_smoke` | Live test of an existing MoE model | Fixture | Acceptance suite | P3.14 | n/a | moe_sse_smoke |
| `moe_sse_smoke` | One streamed response from an existing MoE model | Fixture | Acceptance suite | P3.14 | n/a | moe_live_smoke |
| `native_sandbox` | Windows sandbox: ACL grants, loopback exemption | Port | Permissions | P0.3 | Partial | sandbox, approved_shell, native WorkspacePolicy |
| `neural_voice_scene` | Offline neural multi-voice scene output | Adapter | Creative tools (Kokoro) | P7 | Missing | voice_scene |
| `neural_voice_worker` | Kokoro-ONNX synthesis worker process | Adapter | Creative tools (Kokoro) | P7 | Missing | neural_voice_scene |
| `permission_panel` | Owner approval and tool-event controls (Qt) | Replace | Slint UI + Permissions | P0.3, P10.8 | Missing | development_shell_v3 |
| `phase2` | Subagent delegation, bounded DAG dispatch, reviewable merges | Port | Worker management | P0.4, P4.1 | Partial | native queue, worker_coordination_runtime |
| `phase2_readonly_worker` | Read-only planner/reviewer/tester subagent | Port | Worker management | P4.2 | Missing |  |
| `platform_roots` | Linux/Windows path and tool roots | Replace | Application services (config) | P0.2 | Missing |  |
| `portable_lock` | Exclusive file locking | Merge | Storage (store lock) | P0.7 | PR #110 | native store lock, execution_gate, admission_broker |
| `preview_host` | Localhost static preview with owned stop | Port | Tools | P4.6 | Missing |  |
| `project_memory` | Versioned project memory (SQLite FTS5) | Port | Memory | P5.2 | Missing | agent_memory, retrieval_fusion |
| `project_tasks` | Import Python projects as agent tasks | Port | Projects | P1.4 | Missing | language_projects |
| `provider_limits` | Per-provider in-process request quota | Port | Providers | P3.1 | Missing | beaver_routing |
| `providers` | OpenAI-compatible chat transport | Port | Providers | P3.1 | Missing | beaver_provider |
| `redesign_shell` | Qt grouped navigation shell | Replace | Slint UI | P10.1 | Missing |  |
| `release_readiness` | Release gate built from local evidence | Port | Acceptance suite | P9.1, P11.5 | Missing | MiniMax *_runtime gates |
| `research_capture` | Owner-reviewed web research with provenance | Port | Tools | P4.6 | Missing |  |
| `resume_reconciliation` | Crash-safe recovery of unfinished tool calls; **not** the legacy blocked state or its recovery step | Port | Recovery | P0.5 | Partial | crash_recovery, timeout_recovery, native recover_active |
| `retrieval_fusion` | Source-aware reranking for memory search | Port | Memory | P5.2 | Missing | project_memory |
| `runtime_metrics` | Host and owned-model process metrics | Port | Diagnostics | P5.10, P9.5 | Missing | efficiency_analytics |
| `sandbox` | Network-isolated verification sandbox | Port | Permissions | P0.3 | Missing | native_sandbox |
| `settings_panel` | Qt Settings page | Replace | Slint UI | P10 | Missing | studio_preferences |
| `skill_registry` | Pinned opt-in agent skill snapshots | Port | Tools (skills) | P4.4 | Missing |  |
| `studio_preferences` | Validated application settings | Port | Application services | P0.2 | Missing | settings_panel |
| `task_journal` | SQLite task and approval journal | Port | Storage | P1.3, P2.5 | Partial | native store + receipts, core |
| `toolchain_paths` | Read-only access to pinned toolchains | Port | Tools | P4.6 | Missing | platform_roots |
| `training_evidence` | Inventory of existing LoRA training artifacts | Port | Training | P6.9, P3.14 | Missing | training_registry |
| `training_registry` | LoRA provenance and versioned job plans | Port | Training | P6.9 | Missing | training_evidence |
| `unity_starter` | Unity 6 project scaffold for installed editors | Adapter | Game engines (Unity) | P7.2 | Missing |  |
| `unreal_linux` | Unreal build detection and archive import | Adapter | Game engines (Unreal) | P7.3 | Missing |  |
| `unsloth_monitor` | Unsloth Studio status and download progress | Adapter | Training (Unsloth) | P6.6 | Missing |  |
| `voice_scene` | Offline multi-voice dialogue (WAV/MP3/SRT) | Adapter | Creative tools | P7 | Missing | neural_voice_scene |
| `wallet` | KDE Wallet storage for API keys | Replace | Secret store (Windows Credential Manager) | P3.6, P9.2 | Missing |  |
| `web_app_builder` | Static web app builder | Port | Projects | P7.1 | Missing |  |
| `workbench_versions` | Conflict-safe editor with file hash and backup | Port | Tools + file changes | P4.6, P10.6 | Missing |  |
| `worker` | Detached persistent per-task worker process | Port | Execution + worker management | P0.4 | Partial | native execution/manager |

## MiniMax Studio Next modules (41)

| Module | Purpose | Disposition | Native target | Phase | Native status | Overlaps |
|---|---|---|---|---|---|---|
| `admission_broker` | Durable admission for cooperating launchers | Port | Application lifecycle | P0.7 | Partial | portable_lock, native store lock |
| `admission_preflight` | Admission preflight check | Port | Application lifecycle | P0.7 | Missing | admission_broker |
| `android_shell_route` | Host capability for the isolated emulator | Port | Remote | P8.4 | Missing |  |
| `approved_shell` | Exact user-approved PowerShell with Job Object cleanup | Port | Execution + Permissions | P0.3, P0.6 | Partial | native_sandbox, native process-tree kill |
| `beaver_provider` | BeaverNet discovery and provider config | Port | Providers | P3.1 | Missing | providers, beaver_training_advisor |
| `beaver_routing` | Per-thread consent and quota-based routing | Port | Providers (routing) | P3.12 | Missing | provider_limits |
| `bridge` | Fixed-operation JSON-lines bridge (708 lines, hub) | Replace | Typed native services | P0.2 | Partial | controller |
| `cancel_runtime` | Graceful cancellation with receipt binding | Port | Worker management | P0.4 | Partial | native stop + receipts |
| `context_capacity` | Per-thread context size selection | Port | Context | P5.3 | Missing | context_budget |
| `context_usage` | Per-turn provider usage evidence | Port | Context | P5.1 | Missing | local_tokenization |
| `continuation_capsule` | Reviewable continuation draft | Port | Conversations | P1.2, P5.3 | Missing | chat_archive |
| `crash_recovery` | Exact crash recovery with no replay; **not** the legacy blocked state or its recovery step | Port | Recovery | P0.5 | Partial | resume_reconciliation, native recover_active |
| `development_shell_v3` | Project-authorized developer commands | Port | Permissions + Execution | P0.3 | Missing | approved_shell |
| `efficiency_analytics` | Bounded analytics of measured evidence | Port | Diagnostics | P5.10 | Missing | runtime_metrics |
| `efficiency_policy` | Per-call usage statistics | Port | Context | P5.1 | Missing | context_usage |
| `event_dispatch` | Wake queue for event delivery | Port | Application services | P0.2 | Missing |  |
| `execution_budget_runtime` | Budget-only runtime overlay | Merge | Execution | P0.6 | PR #110 | native budgets |
| `execution_gate` | Exclusive model admission | Port | Model lifecycle | P3.11 | Missing | portable_lock |
| `external_workspace` | External project registry | Port | Projects | P1.1 | Missing |  |
| `first_turn_native` | Allocates a conversation before the first turn | Port | Conversations | P1.2 | Partial | chat_sessions, native sessions |
| `large_context_runtime` | 1M-context runtime variants | Port | Context | P5.3 | Missing |  |
| `test_mobile_pairing` | Pairing tests | Fixture | Acceptance suite | P8.3 | n/a |  |
| `test_native_full_access_146` | Live Full Access entry-point tests | Fixture | Acceptance suite | P0.3 | n/a | live_permission_e2e |
| `test_project_continuity` | Project continuity tests | Fixture | Acceptance suite | P1.2, P2.2 | n/a |  |
| `test_shutdown_prepare` | Shutdown preparation tests | Fixture | Acceptance suite | P0.7 | Partial | native shutdown test |
| `test_timeout_recovery` | Timeout recovery tests | Fixture | Acceptance suite | P0.5 | n/a |  |
| `test_worker_coordination_149_live` | Live worker dependency/conflict test | Fixture | Acceptance suite | P0.4 | Partial | native queue test |
| `test_worker_followup_149_live` | Live worker follow-up test | Fixture | Acceptance suite | P0.4 | n/a |  |
| `test_worker_isolation_148_live` | Live stop/resume of one of three workers | Fixture | Acceptance suite | P0.4 | Partial | native stop/resume test |
| `timeout_recovery` | New instruction after a proven timeout; no replay; **not** the legacy blocked state or its recovery step | Port | Recovery | P0.5 | Partial | native recover_session |
| `wireless_pairing` | Private Tailscale pairing transport | Port | Remote | P8.3 | Missing |  |
| `worker_assignment` | Reads a worker's original assignment | Port | Worker management | P0.4 | Missing |  |
| `worker_batch` | Operator recovery of a settled worker (batch) | Merge | Recovery | P0.4, P0.5 | Partial | worker_context, worker_independent |
| `worker_context` | Operator recovery of a settled worker (context) | Merge | Recovery | P0.4, P0.5 | Partial | worker_batch, worker_independent |
| `worker_control_runtime` | Selects the pinned worker-control runtime | Replace | Worker management | P0.4 | n/a | worker_recovery_runtime |
| `worker_coordination_runtime` | Release gate for live-tested coordination | Fixture | Acceptance suite | P0.4 | n/a | phase2 |
| `worker_delivery_runtime` | Pins the worker-delivery runtime | Fixture | Acceptance suite | P0.4 | n/a |  |
| `worker_followup_runtime` | Pins the live-tested follow-up runtime | Fixture | Acceptance suite | P0.4 | n/a |  |
| `worker_independent` | Operator recovery of a settled worker (independent) | Merge | Recovery | P0.4, P0.5 | Partial | worker_batch, worker_context |
| `worker_recovery_runtime` | Pins the worker-recovery runtime | Replace | Worker management | P0.4 | n/a | worker_control_runtime |
| `workspace_file_delete` | Single-file deletion without a shell | Port | Permissions | P0.3 | Partial | native WorkspacePolicy.validate_write |

## How to use this map

- When a phase starts, its modules here are the behavioral spec. Read the legacy
  module and its tests; write the Rust service and a Rust test for each contract.
- Update the native status column in the same PR that changes it.
- Do not retire a legacy module until its native replacement passes the parity
  fixture listed for it (ADR-001).
