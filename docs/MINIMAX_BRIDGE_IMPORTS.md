# MiniMax bridge import map — the not-staged modules and the live IPC surface

Issue: #13 (P0.1 — Merger inventory). Roadmap: [P0.1](ROADMAP.md#p01--merger-inventory).

Status: the bridge import surface is mapped. The live bridge dispatches **90
operations** and imports **76 local modules**. **61** of those modules are not
staged as reference copies and had no disposition; they are mapped below.
**21** further modules that an earlier list named are no longer imported by the
live bridge but still exist on disk; they are mapped separately in section 5.

This document supersedes the 67-module list in `docs/MERGER_INVENTORY.md`.
That list was derived from a 708-line bridge; the live bridge is 1023 lines and
its import set changed. The old list is kept in `docs/MERGER_INVENTORY.md` as a
historical record and is marked as superseded there.

Re-measured on 2026-12-18 against the live 1.0.60 tree: the operation count is
unchanged at 90, and the import set grew by one module — `paired_phone`
(scan-once phone pairing over the owner's tailnet), added by the 1.0.60
release. Section 3 resolves it against the existing mobile-pairing modules and
section 4 maps it as `Merge`.

Method: AST-only static reads of the live source. Nothing was imported,
executed or otherwise run; no live file was modified. Dispositions follow
ADR-009 (Port / Adapter / Replace / Merge / Fixture) and reuse the native
target and phase vocabulary already used by `docs/MERGER_INVENTORY.md`, so the
two documents can be read as one map.

## 1. The live IPC surface

| Property | Value |
|---|---|
| Live bridge file | `C:\AI\Projects\MiniMax-Studio-Next\bridge.py` |
| SHA-256 | `1F61B2A13BD000ADE7B29B7FFDDC6F2C8035301D886E64FE24E868EF033B47DA` |
| Size | 1023 lines, 56,913 bytes |
| Shape | class `Bridge` with 12 methods (`call`, `snapshot`, `owned`, `idle`, `drain`, `abandon_run`, `continuity_checkpoint`, `resume_phone`, `_event_failed`, `_finish`, `_fail_send`, `__init__`) |
| Dispatched operations | **90** |
| Local module imports | **76**, all present on disk |

The 90 operations, as measured from the operation tests in `Bridge.call` — both
the `op == "name"` form and the `op in ("name", "other")` tuple form:

`adaptive_auto`, `adaptive_policy`, `adaptive_prepare`, `adaptive_status`,
`adaptive_validate`, `agents`, `archive`, `auto_compact_policy`, `beaver_policy`,
`beaver_project_policy`, `beaver_refresh`, `capabilities`, `checkpoint`,
`checkpoints`, `chief_steer`, `close_check`, `context_capacity`,
`context_capsule_create`, `context_capsule_preview`, `context_compact`,
`context_inspect`, `context_mode`, `context_status`, `development_shell_decide`, `development_shell_run_queued`,
`development_shell_set`, `development_shell_status`, `efficiency_policy`,
`file`, `files`, `fork`, `handoffs`, `last_receipt`, `mcp`,
`mcp_discovery_policy`, `mcp_test`, `mobile_pair_reveal`, `mobile_pair_start`,
`mobile_pair_status`, `mobile_pair_stop`, `models`, `new`, `parent_resume`,
`plugins`, `polystrata_policy`, `project`, `project_continuity_checkpoint`,
`project_continuity_status`, `project_efficiency_note_add`,
`project_efficiency_note_revoke`, `ptc_policy`, `quota_refresh`, `reconcile`,
`recover`, `rename`, `reply_errors`, `reviewer_status`, `reviewer_stop`,
`send`, `set_model`, `shutdown_abort`, `shutdown_prepare`, `skill_read`, `skill_search`,
`skill_stats`, `snapshot`, `source_map_search`, `stop`, `subagent_activity`,
`subagent_control`, `subagent_detail`, `subagent_followup`,
`subagent_recover`, `subagent_recover_batch`, `subagent_steer`,
`subagent_summary`, `timeout_recover`, `turn_change_diff`,
`turn_change_history`, `turn_changes`, `versions`, `web_plugin_catalog`,
`web_research_enable`, `web_research_grant`, `web_research_status`,
`workspace_create_at`, `workspace_location`, `workspace_open`,
`workspace_pick`, `workspace_preview`.

This is the operation set the native `studio-core` IPC surface has to cover.
The per-operation module attribution was measured too, but the bridge routes
most operations through helper methods, so the attribution is not complete
enough to publish as a contract; it is kept in the local audit output instead.

## 2. Composition of the live import surface

| Group | Count |
|---|---|
| Local modules imported by the live bridge | 76 |
| — of those, staged as reference copies | 15 |
| — of those, **not staged** (mapped in section 4) | **61** |
| Previously listed as "imported but not staged", still imported | 46 |
| Previously listed, **no longer imported** (mapped in section 5) | 21 |

The 61 not-staged modules live in two roots: the Studio Next source root and
the companion CLI source root. "CLI" in the table marks the modules the Studio
loads from the MiniMax CLI project; they are a separate application surface
and are not part of the Studio Next tree.

## 3. Duplicates found in the not-staged set

| Capability | Modules | Resolution |
|---|---|---|
| Developer command approval | `development_shell_v2`, `development_shell_v3` (staged) | Merge into `development_shell_v3` |
| Worker runtime pins | `native_worker_independent_runtime`, `native_worker_shell_runtime`, `native_worker_shell_entry`, `native_worker_batch_runtime`, `native_worker_context_runtime`, `active_steering_runtime`, `chief_steering_runtime`, `recovered_worker_shell_runtime`, `shell_runtime_v3` | Replace: one native worker-management service with explicit runtime selection, not nine Python pins |
| Worker control | `worker_controls`, `recovered_worker_controls`, `active_worker_steering`, `chief_steering` | Merge into one owner-bound control request path |
| Runtime health | `native_terminal`, `chief_runtime_health`, `native_inspector` | Merge into one read-only diagnostics service |
| Context continuity | `context_runner`, `ptc_context`, `ptc_extended`, `phase4_context`, `context_tax` | Merge into the native context service (P5) |
| Efficiency | `advanced_efficiency`, `efficiency_evidence`, `efficiency_policy` (staged) | Merge into the native diagnostics service (P5.10) |
| Worker recovery | `worker_recovery`, `worker_delivery_recovery`, `terminated_recovery`, `terminated_orphan_recovery`, `desktop_recovery` | Merge into the native recovery service (P0.5); the chat never locks, so the legacy blocked state and its recovery step are not carried over (IMPLEMENTATION_PLAN 7.4) |
| MCP | `managed_mcp`, `mcp_discovery_hints`, `studio_tools` (CLI) | Merge into the native tools service (P4.4/P4.5) |
| Quota | `quota_status`, `quota_observations` | Merge into the native provider service (P3.12) |
| Project memory | `project_continuity`, `project_efficiency_notes` | Merge into the native memory service (P5.2) |
| Admission | `managed_admission`, `chief_admission_queue`, `admission_broker` (staged), `execution_gate` (staged) | Merge into the native lifecycle service (P0.7 / P3.11) |
| Phone pairing | `mobile_pairing`, `paired_phone`, `wireless_pairing` (staged) | Merge into one native pairing service (P8.3) |

## 4. The 61 not-staged modules

Native status uses the legend of `docs/MERGER_INVENTORY.md`: **Partial** = some
behavior exists natively today, **Missing** = nothing native yet, **n/a** = not
applicable.

| Module | Root | Lines | Contract | Disposition | Native target | Phase | Native status |
|---|---|---|---|---|---|---|---|
| `acp_desktop` | CLI | 121 | Bounded ACP session operations on Studio-owned sessions only | Port | Conversations | P1.2 | Missing |
| `active_worker_steering` | Studio | 87 | Operator mailbox for active normal-route workers; no native DB writes | Port | Worker management | P0.4 | Missing |
| `adaptive_continuity` | Studio | 293 | Guarded local adaptive continuation; no automatic replay or provider switching | Port | Conversations | P1.2 | Missing |
| `advanced_efficiency` | Studio | 196 | Efficient local routing; no external classifier, no hidden provider approval | Port | Diagnostics | P5.10 | Missing |
| `agent_team_summary` | Studio | 26 | Owner-scoped activity projection; no transcript reads | Port | Worker management | P0.4 | Missing |
| `agent_team_view` | Studio | 100 | Read-only, parent-bound worker transcript projection | Port | Worker management | P0.4 | Missing |
| `backend` | CLI | 177 | Standalone CLI transport, session persistence, bounded catalog access | Replace | Typed native services (`studio-cli`) | P0.2 | Partial |
| `chief_admission_queue` | Studio | 282 | Explicitly approved tasks for the original Chief | Port | Application lifecycle | P0.7 | Missing |
| `chief_diagnostics` | CLI | 59 | Read-only reconciliation of the Chief ledger and Studio handoffs | Port | Diagnostics | P5.10 | Missing |
| `chief_handoff` | CLI | 97 | Studio to native Chief user-message handoff; never impersonates Chief | Port | Application services | P0.2 | Missing |
| `chief_runtime_health` | CLI | 61 | Read-only native runtime health; never mutates the ledger | Port | Diagnostics | P5.10 | Missing |
| `chief_steering` | Studio | 114 | Chief operator steering, scoped to the exact current run | Port | Worker management | P0.4 | Missing |
| `context_runner` | Studio | 238 | Next-only per-thread context mode; original transport untouched | Port | Context | P5.3 | Missing |
| `context_tax` | Studio | 48 | Read-only context-tax metrics from the latest call, retaining no text | Port | Context | P5.1 | Missing |
| `desktop_compat` | CLI | 282 | Local desktop capability equivalents; never a Chief Bot impersonator | Replace | Application services | P0.2 | Missing |
| `desktop_recovery` | CLI | 91 | Bounded local inspection and recovery; never mutates the native ledger | Port | Recovery | P0.5 | Missing |
| `development_shell_v2` | Studio | 288 | Project-authorized developer commands with reviewed expansion | Merge | Permissions + Execution (`development_shell_v3`) | P0.3 | Missing |
| `development_workspace` | Studio | 309 | Bounded development workspace, revision-safe editing, local Git inspection | Port | Tools | P4.6 | Missing |
| `efficiency_evidence` | Studio | 84 | Project-scoped local evidence and provider-aware task measurements | Port | Diagnostics | P5.10 | Missing |
| `focused_runtime` | Studio | 43 | Separate focused CLI acceptance gate | Fixture | Acceptance suite | P9.1 | n/a |
| `launch_integrity` | Studio | 83 | Per-launch bounded parallel verification of runtime inventories | Port | Application lifecycle | P0.7 | Missing |
| `local_source_map` | Studio | 175 | Local source map and project-scoped evidence; no cloud calls | Port | Tools | P4.6 | Missing |
| `managed_admission` | Studio | 214 | Studio production-side admission and durable settlement | Port | Application lifecycle | P0.7 | Missing |
| `managed_mcp` | Studio | 167 | Explicitly registered local stdio MCP servers | Port | Tools (MCP) | P4.5 | Missing |
| `managed_migration` | Studio | 219 | Stage and verify the original team without modifying the native ledger | Port | Worker management | P4.1 | Missing |
| `managed_schedules` | Studio | 215 | Studio-local interval scheduling with durable occurrence claims | Port | Tools | P4.6 | Missing |
| `managed_team` | Studio | 356 | Studio-owned Chief/worker scheduler over the guarded CLI | Port | Worker management | P0.4 | Missing |
| `management` | Studio | 421 | Next-owned management operations; no global mutations | Port | Application services | P0.2 | Missing |
| `mcp_discovery_hints` | Studio | 56 | Per-thread approval to share only matching cached MCP tool names | Port | Tools (MCP) | P4.5 | Missing |
| `mobile_pairing` | Studio | 277 | Mobile TLS session sharing the desktop Bridge owner | Port | Remote | P8.3 | Missing |
| `native_change_evidence` | Studio | 130 | Bounded read-only native edit evidence; paths only | Port | Tools | P4.6 | Missing |
| `native_independent_receipt` | Studio | 112 | Reconcile one native worker host batch without completing the parent | Port | Worker management | P0.4 | Missing |
| `native_inspector` | CLI | 50 | Read-only native Inspector calls with sanitized exports | Port | Diagnostics | P5.10 | Missing |
| `native_terminal` | Studio | 88 | Read-only native runtime health; never mutates the ledger | Port | Diagnostics | P5.10 | Missing |
| `native_worker_independent_runtime` | Studio | 34 | Runtime pin: inventory and acceptance gate only | Replace | Worker management | P0.4 | n/a |
| `native_worker_receipt` | Studio | 95 | Separate native worker completion from the parent run | Port | Worker management | P0.4 | Missing |
| `ordered_timeline` | Studio | 113 | Provider-visible parts in arrival order, retaining no reasoning text | Port | Conversations | P1.2 | Missing |
| `paired_phone` | Studio | 312 | Scan-once phone pairing over the owner's tailnet | Merge | Remote | P8.3 | Missing |
| `parent_resume` | Studio | 42 | Explicit continuation of an operator-stopped main turn | Port | Recovery | P0.5 | Missing |
| `phase2_capabilities` | Studio | 31 | Capability audit report: evidence and gaps, not parity claims | Fixture | Acceptance suite | P9.1 | n/a |
| `phase4_context` | Studio | 242 | Guarded ACP context commands, local context policy, measured receipts | Port | Context | P5.3 | Missing |
| `polystrata_provider` | Studio | 80 | Pinned local PolyStrata OpenAI-compatible provider route | Port | Providers (PolyStrata) | P3.1 | Missing |
| `project_continuity` | Studio | 132 | Local project continuity; no transcript or credentials copied | Port | Memory | P5.2 | Missing |
| `project_efficiency_notes` | Studio | 87 | Local-only durable, approved project notes retrieved on demand | Port | Memory | P5.2 | Missing |
| `ptc_context` | Studio | 52 | PTC-safe native context operations, preserving the pinned tool mode | Port | Context | P5.3 | Missing |
| `ptc_extended` | Studio | 81 | Extended PTC with exact artifact acceptance | Port | Context | P5.3 | Missing |
| `quota_observations` | Studio | 78 | Account-wide quota observations, independent of single model turns | Port | Providers | P3.12 | Missing |
| `quota_status` | Studio | 91 | Bounded sanitized account quota reads via the upstream OAuth client | Port | Providers | P3.12 | Missing |
| `review_controller` | Studio | 618 | Opt-in completion-event review controller; never polls a remote conversation | Port | Worker management | P4.2 | Missing |
| `run_limits` | Studio | 20 | Next-only execution budget | Merge | Execution (native budgets) | P0.6 | Partial |
| `send_failure` | Studio | 24 | A failed send must never leave its admission reservation orphaned | Port | Application lifecycle | P0.7 | Missing |
| `shell_approval_queue` | Studio | 151 | Explicit exact approvals recorded independently of execution admission | Port | Permissions | P0.3 | Missing |
| `shell_diagnostics` | Studio | 70 | Bounded classification of shell result metadata | Port | Diagnostics | P5.10 | Missing |
| `snapshot_delta` | Studio | 44 | Revisioned desktop snapshots | Port | Tools | P4.6 | Missing |
| `studio_config` | Studio | 41 | Single place for runtime values that used to be hard coded | Port | Application services (config) | P0.2 | Missing |
| `studio_scopes` | CLI | 94 | Studio-owned workspace and main-agent profile scopes | Port | Application services | P0.2 | Missing |
| `studio_tools` | CLI | 175 | Local skill authoring, scoped MCP and offline validation | Port | Tools (skills) | P4.4 | Missing |
| `thinking_view` | Studio | 32 | Bounded transient provider-event display | Replace | Slint UI | P10 | Missing |
| `turn_changes` | Studio | 496 | Per-turn workspace changes observed from local bytes, never from model prose | Port | Tools + file changes | P4.6, P10.6 | Missing |
| `web_runtime` | Studio | 123 | Evidence-bound public research runtime; session-only web fetch grants | Port | Tools | P4.6 | Missing |
| `worker_recovery` | Studio | 119 | Explicit operator recovery of a settled native worker; no DB writes | Port | Recovery | P0.5 | Missing |

### 4.1 Disposition totals for the not-staged set

| Disposition | Count |
|---|---|
| Port | 52 |
| Merge | 3 |
| Replace | 4 |
| Fixture | 2 |
| Adapter | 0 |
| **Total** | **61** |

The non-Port modules are `development_shell_v2`, `run_limits` and
`paired_phone` (Merge), `backend`, `desktop_compat`,
`native_worker_independent_runtime` and `thinking_view` (Replace), and
`focused_runtime` and `phase2_capabilities` (Fixture) — nine in total; the
remaining 52 are Port. No module in this set is an Adapter: none of them
drives an external tool binary, unlike the Blender/Unity/Unreal/Kokoro set
that was staged earlier.

## 5. Modules no longer imported by the live bridge, still on disk

These 21 modules were named by the earlier 67-module list. The live bridge
does not import them any more, but every one of them still exists on disk, so
none of them may be deleted on the assumption that they are dead.

| Module | Root | Lines | Contract | Disposition | Native target | Phase | Native status |
|---|---|---|---|---|---|---|---|
| `active_steering_runtime` | Studio | 44 | Pinned normal worker runtime with live-verified active steering | Replace | Worker management | P0.4 | n/a |
| `android_test_candidate` | Studio | 304 | Restricted Android test adapter for the isolated emulator | Fixture | Acceptance suite | P8.4 | n/a |
| `chief_steering_runtime` | Studio | 36 | Select a pinned Chief-steering overlay only after the budget route is verified | Replace | Worker management | P0.4 | n/a |
| `development_command_catalog_v3` | Studio | 856 | Project-scoped developer command families; no shell interpolation | Merge | Permissions (`development_shell_v3`) | P0.3 | Missing |
| `efficient_development_runtime` | Studio | 52 | Hash-bound efficiency overlay for approved development runtimes | Replace | Permissions + Execution | P0.3 | n/a |
| `milestone_evidence` | Studio | 137 | Local operator-run test evidence; never accepts a model's completion claim | Fixture | Acceptance suite | P9.1 | n/a |
| `native_full_access` | Studio | 362 | Native Full Access shell route; use only through checked admission | Port | Permissions | P0.3 | Missing |
| `native_lane` | Studio | 220 | User-triggered native desktop lane for fixed read-only Space queries | Port | Tools | P4.6 | Missing |
| `native_worker_batch_runtime` | Studio | 34 | Runtime pin: inventory and acceptance gate only | Replace | Worker management | P0.4 | n/a |
| `native_worker_context_runtime` | Studio | 34 | Runtime pin: inventory and acceptance gate only | Replace | Worker management | P0.4 | n/a |
| `native_worker_shell_entry` | Studio | 60 | Worker-only host entry; validates task, parent reservation and owner | Replace | Worker management | P0.4 | n/a |
| `native_worker_shell_runtime` | Studio | 38 | Verified background-worker shell runtime | Replace | Worker management | P0.4 | n/a |
| `provider_failover` | Studio | 13 | Conservative provider selection; no remote dispatch or tool execution | Port | Providers | P3.12 | Missing |
| `recovered_worker_controls` | Studio | 114 | Owner-bound worker control requests; only the native owner executes them | Port | Worker management | P0.4 | Missing |
| `recovered_worker_shell_runtime` | Studio | 22 | Live-verified recovered worker shell overlay; never replaces the normal route | Replace | Worker management | P0.4 | n/a |
| `shell_runtime_v3` | Studio | 41 | Shell runtime pin | Replace | Worker management | P0.4 | n/a |
| `space_browser` | Studio | 332 | Native Space browser; reads exact tool receipts, never private endpoints | Port | Tools | P4.6 | Missing |
| `terminated_orphan_recovery` | Studio | 114 | Startup reconciliation for a narrowly proven dead-owner failure | Port | Recovery | P0.5 | Missing |
| `terminated_recovery` | Studio | 125 | Strict read-only proof of a settled terminated parent failure | Port | Recovery | P0.5 | Missing |
| `worker_controls` | Studio | 121 | Owner-bound worker control requests; only the native owner executes them | Port | Worker management | P0.4 | Missing |
| `worker_delivery_recovery` | Studio | 135 | Read-only proof of settled worker failure and premature delivery | Port | Recovery | P0.5 | Missing |

## 6. What this closes and what stays open

**Closed for P0.1**

- Every module the live bridge imports now has exactly one disposition, a
  native target and a phase, so the bridge's dependency surface is fully
  mapped. The previous gap ("the 67 modules imported by `bridge` but not
  staged") is closed against the **live** bridge rather than the older
  snapshot.
- The live IPC operation surface is measured at 90 operations and pinned to
  the bridge file's SHA-256.

**Still open**

- **Nothing was run.** These are declared contracts read from docstrings,
  public symbols and imports. Each must be confirmed against behavior when
  its phase starts, per ADR-001 and ADR-009.
- The 39 drifted MiniMax contracts listed in
  [`docs/LEGACY_BASELINE.md`](LEGACY_BASELINE.md) are not re-confirmed by this
  document; the dispositions here describe the current live modules, but the
  *staged copies* of 39 of them still describe an older contract.
- The per-operation module attribution is incomplete and is not published as a
  contract.
- Ten of the 60 — `acp_desktop`, `backend`, `chief_diagnostics`,
  `chief_handoff`, `chief_runtime_health`, `desktop_compat`, `desktop_recovery`,
  `native_inspector`, `studio_scopes` and `studio_tools` — belong to the **CLI**
  application surface, not the Studio Next tree. Mapping them here records the
  boundary; it does not merge that application into the merger scope. The other
  50 live in the Studio Next root.

## 7. Reproduction

The committed tool reproduces these measurements. It takes every path as an
argument and hardcodes nothing about any machine:

```bash
python tools/p01_audit.py bridge \
  --bridge <studio-next-root>/bridge.py \
  --minimax-root <studio-next-root> \
  --cli-root <minimax-cli-studio-root> \
  --out <output-dir>
```

It writes `bridge_imports.json` with the live bridge digests, the 90 operation
names and the 76 local imports with their contract summaries.

The supporting scans for the other sections of this issue use the same tool:

```bash
python tools/p01_audit.py drift \
  --manifest <staging-root>/source-audit.json \
  --reference-root <staging-root>/reference \
  --minimax-root <studio-next-root> \
  --mingbird-root <phase7-source>/replacement_app \
  --out <output-dir>

python tools/p01_audit.py secrets \
  --repo-root <checkout> --reference-root <staging-root>/reference --out <output-dir>

python tools/p01_audit.py licenses \
  --manifest-path <checkout>/rust/Cargo.toml --out <output-dir>
```
