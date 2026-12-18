# Unified implementation plan

Issue: #13 (P0.1 — Merger inventory). Roadmap: [P0.1](ROADMAP.md#p01--merger-inventory).

Status: the three previous roadmaps are reconciled into one plan, the target
stack is fixed as native Rust with a Slint desktop UI, and the module map is
carried over from the two disposition tables. Three items still need the owner's
sign-off; they are listed in section 8 and none of them blocks starting P0.2.

## 1. What this plan is

`docs/ROADMAP.md` is the supplied master roadmap and stays authoritative for
*what* has to exist. This plan is authoritative for *how the work is ordered*:
which legacy module lands in which phase, what has to be true before a phase
is called done, and where the previous roadmaps disagree with the master one.

The plan is built from evidence already committed to this repository:

- `docs/MERGER_INVENTORY.md` — 113 staged legacy reference modules, each with
  one disposition.
- `docs/MINIMAX_BRIDGE_IMPORTS.md` — 81 further modules the live bridge
  imports or has imported, each with one disposition.
- `docs/LEGACY_BASELINE.md` — which legacy contracts are confirmed against the
  live source and which are stale.
- `docs/LICENSE_SECRET_AUDIT.md` and `docs/DECISIONS.md` — the licensing
  decisions that constrain the release.

## 2. Target stack

**The new Mingbird AI Studio is native Rust with a Slint desktop UI. Nothing
else is the target stack.**

- The desktop UI is Slint. The legacy Tauri and React/Vite front ends are
  reference behaviour to port, not an architecture to keep.
- The application core is Rust. The legacy Python modules are the behavioural
  specification for the Rust implementation. They are never imported as-is
  (ADR-009), and they are never vendored into the shipped tree.
- Python, JavaScript and other languages remain supported **external**
  development tools and training runtimes. That is different from being part
  of the application.
- Temporary migration adapters are allowed only with explicit removal
  criteria. The policy that applies is the one recorded in the legacy
  roadmap extension: an adapter must be named, feature-gated, kept out of the
  startup and core path, and removed only after Rust parity tests pass, live
  native acceptance passes, data migration is verified with rollback, the
  adapter has been disabled in a production build for two release cycles, and
  the deletion is covered by a test or build.

The native workspace already exists: `studio-core` (execution, manager, typed
models, store, security), `studio-cli` and `studio-ui` (Slint).

## 3. The roadmaps being reconciled

| Source | What it is | How it maps here |
|---|---|---|
| `docs/ROADMAP.md` (P0–P11, ~100 phases) | The supplied master roadmap | Stays authoritative for scope and order of the phases themselves. Section 4 flags the one line in it that contradicts the target-stack decision. |
| MiniMax Studio Next roadmap extension, 2026-12-16 (`P0`–`P3` plus a "Native Rust migration" section) | The legacy app's own queued requirements: interrupted turns and roadmap recovery, Hermes-style project threads, coordinated local inference, release acceptance | Its **P0–P8 numbering is the legacy app's own and does not carry over**. Its content maps to P0.5, P0.7 and P0.8 (recovery), P1.1 and P1.2 (projects and threads), P3.2 (local inference), P2.1 (persistent roadmap) and P11 (acceptance). Its "Native Rust migration" section is the origin of the target-stack decision in section 2. |
| Mingbird Phase 7 `PLATFORM_ROLES.md` (owner decision, 2026-11-20) | Linux is the primary Mingbird app for everything except Windows specialties; Windows is the game modding and reverse-engineering specialist; preserve the original OpenCode until independently tested and approved for retirement | The role split is **kept** and becomes a phase constraint: P6 (training, ROCm/HIP, Unsloth) and P7.2–P7.5 (Unity, Unreal, Blender, game workflows) are not scoped for the Windows host. The platform-host question is open item 8.1. |
| The two disposition tables | 195 legacy modules with one disposition each | Carried into section 5 and the phase gates in section 6. |

Nothing was dropped in the reconciliation: every requirement in the legacy
extension appears under a phase of the master roadmap, and every module in the
two maps appears exactly once.

## 4. Documents that say otherwise

Two statements in the repository contradict the fixed target stack. Both are
open evaluation items that the decision has now closed.

| Document | Statement | Correction |
|---|---|---|
| `docs/ARCHITECTURE.md` | "Evaluate Tauri necessity." | **Corrected.** The decision is Slint; Tauri is not evaluated further. The legacy Tauri shell is reference behaviour. |
| `docs/ROADMAP.md`, P0.2 | "Evaluate whether Tauri remains necessary when using Slint." | **Flagged, not rewritten.** The master roadmap is the owner's document, so the line is left in place and a note is added next to it pointing at this plan and at ADR-002. Closing it needs the owner's sign-off. |

Every other statement in the repository is consistent with the target stack.
The roadmap's "Do not retain Python as the permanent application bridge", "Do
not retain React/Vite as the permanent desktop interface" and "Preserve Python,
JavaScript, and other languages as supported external development tools" all
hold, and the plan is built on them.

## 5. The module map by phase

195 legacy modules carry exactly one disposition: **128 Port**, 25 Replace,
21 Fixture, 12 Adapter, 9 Merge. Native status today: **136 Missing**, 26
Partial, 2 delivered by PR #110, 30 not applicable, 1 package marker.

| Roadmap phase | Modules | What the phase delivers |
|---|---|---|
| P0.2 | 11 | Native Rust architecture: typed service contracts, versioned interfaces, consistent error handling |
| P0.3 | 13 | Exact Hermes Full Access behavioural parity, including the permission engine |
| **P0.4** | **33** | Worker lifecycle — the largest single block of work |
| P0.5 | 10 | Interrupted-turn recovery, no replay of completed side effects |
| P0.6 | 2 | Execution management, budgets and run limits |
| P0.7 | 8 | Application lifecycle: admission, settlement, launch and shutdown |
| P1.1 | 2 | Project architecture |
| P1.2 | 8 | Conversation management and Hermes-style project threads |
| P1.3 | 2 | Persistent storage |
| P1.4 | 1 | Project migration |
| P3.1 | 5 | Cloud provider integrations |
| P3.2 | 1 | Universal local inference architecture |
| P3.6, P3.8, P3.11 | 3 | Hugging Face authentication, universal model library, model lifecycle |
| P3.12 | 4 | Intelligent model routing and provider failover |
| P3.14 | 2 | Preserve existing backend evidence |
| P4.1, P4.2, P4.3 | 5 | Agent coordination, independent review, agent harness |
| P4.4, P4.5 | 6 | Skills and extensions, MCP integration |
| **P4.6** | **18** | Development tool integration, workspace and file-change surfaces |
| P5.1, P5.2, P5.3 | 16 | Token and usage efficiency, persistent memory, long-context management |
| P5.10 | 9 | Efficiency diagnostics |
| P6.x | 5 | Training: architecture, dataset library, Unsloth, job management |
| P7.x | 11 | Universal development workspace and the Unity, Unreal, Blender and game workflows |
| P8.3, P8.4 | 6 | Remote protocol and Android development tools |
| P9.1, P9.3 | 7 | Functional audit and testing |
| P10.x | 7 | Native Slint interfaces, including the Changes view and the About screen |

The heaviest phases are P0.4 (33), P4.6 (18), P0.3 (13) and P0.2 (11). They
are the critical path, and P0.4 is the phase with the most duplicated legacy
implementations: nine worker-runtime pins collapse into one native
worker-management service.

## 6. How a phase is done

Every phase follows the same shape, so "done" means the same thing everywhere:

1. **Confirm the contract.** The legacy modules in the phase are re-confirmed
   against the live source, or their drift is resolved. 39 MiniMax contracts
   are currently stale and are re-confirmed when their phase starts.
2. **Implement in Rust.** The module's disposition decides the shape: Port
   reimplements it in Rust with the legacy module as the specification,
   Replace drops it for native code, Merge folds it into an existing module,
   Fixture converts it into a Rust test or an acceptance receipt, and Adapter
   keeps an external tool behind a bounded subprocess.
3. **Write the parity fixture.** A legacy module is retired only after its
   native replacement passes its parity fixture (ADR-009). Until then the
   legacy module stays, and the inventory keeps both.
4. **Prove it.** CI covers synthetic behavior; Windows hardware, live provider
   and live application tests need separate receipts (ADR-008). A phase is not
   done on a green unit test alone.
5. **Record it.** The change goes into `docs/TEST_EVIDENCE.md` with what was
   implemented, what was tested automatically, what was tested live, and what
   was not tested at all. The three are never blurred.

The phase gate is the same for every phase: **no module is retired before its
parity fixture passes, and no phase is reported complete without receipts for
both the synthetic and the live case.**

## 7. Three features with a fixed design

Sections 7.1 and 7.2 are features the legacy map does not carry at all.
Section 7.3 is a feature the legacy app does carry: its design is settled, and
the native mobile phase keeps it.

### 7.1 The Changes view (P10.6)

The new app's Changes view must show **every file that was written or edited
during the turn**, wherever it lives:

- inside the chat's workspace;
- outside it — a sibling git worktree, another folder, or any other path the
  turn touched;
- changed by a shell command, not only by a write or edit tool call.

Paths outside the workspace are shown with their full path, so the user can
tell them apart from workspace files. The sensitive-name and size exclusions
stay: hidden and sensitive-name files, cache and build directories, emulator
disks and AVD storage stay out, and large files may be metadata-only. The view
is an observation, not proof of authorship: a file is reported as changed when
its content changed, and the distinction between "changed", "added",
"removed" and "unconfirmed" is kept rather than flattened.

This is a requirement for the **new Rust application only**. It is not a
change to the legacy MiniMax Studio Next app.

### 7.2 The About screen (P10.1)

Slint is used under `LicenseRef-Slint-Royalty-free-2.0` (ADR-010). That choice
carries an obligation: an **About screen, reachable from the top-level menu,
that shows the `AboutSlint` widget**, or the attribution badge on the public
download page. Embedded-systems use is excluded.

The About screen is therefore part of P10.1, not an afterthought of
packaging, and it is a release blocker for the Slint license terms — not only
a UI nicety. It also has to carry the project's own attribution (MIT or
Apache-2.0, ADR-011).

### 7.3 Phone pairing (P8.1, P8.3)

The legacy app ships a scan-once phone pairing design, and the new Rust app's
mobile phase keeps the same shape:

- pairing happens **once**, with a one-time code or a QR code that carries it;
- the connection rides **Tailscale HTTPS**, with **no certificate import** —
  the owner's tailnet already carries the trust;
- the pairing is **saved** and survives restarts;
- the PC stores only a **hash of the token**, never the token itself;
- a **Remove phone** button, so a pairing can be revoked from the PC.

The live implementation is `paired_phone.py` in MiniMax Studio Next (312 lines,
"Scan-once phone pairing over the owner's tailnet."), imported by the live
bridge since the 1.0.60 release. It is mapped in
[`docs/MINIMAX_BRIDGE_IMPORTS.md`](MINIMAX_BRIDGE_IMPORTS.md) as a `Merge` with
the older `mobile_pairing` and `wireless_pairing` modules, into one native
pairing service (P8.3) — three legacy modules, one native service.

This is a behavioural reference for the mobile phase, not a verification claim:
no legacy code was run here.

### 7.4 A chat never locks (P0.5)

The owner's requirement (2026-12-18, also in roadmap PR #112): **a chat must never lock** when
the user stops a turn or something goes wrong. The old app's blocked state and
its "Check interruption recovery" step are **not ported** — the user finds
them unintuitive.

The behaviour the new app owes:

- the chat stays usable, and the next message just sends;
- the app itself makes sure the stopped run is really over — it ends its own
  process tree and settles the state — without asking the user for anything;
- nothing is replayed automatically;
- a short note says the turn stopped partway, and what changed.

So the legacy modules that lock are not ported as they stand. What is ported
is the *mechanism* — no replay of completed side effects, and the recovery
happening without the user — not the lock. The affected legacy modules are
marked "not carried over" in `docs/MERGER_INVENTORY.md`.

The same rule holds for the phone: there is no unlock step against the new
app, so the phone client never offers one either.

**Acceptance for P0.5**

| # | Criterion | How it is checked |
|---|---|---|
| 7.4.1 | Stopping a turn leaves the chat sendable | a fixture stops a turn mid-run and sends the next message, with no unlock step in between |
| 7.4.2 | The stopped run is really over | the fixture asserts the process tree is gone and the state is settled, with no user action |
| 7.4.3 | Nothing is replayed | the fixture asserts no completed side effect runs a second time |
| 7.4.4 | The user is told briefly | the fixture asserts one short note naming what stopped and what changed, and no blocked state |

## 8. Open items for sign-off

None of these blocks starting P0.2.

| # | Item | Why it needs the owner | Recommendation |
|---|---|---|---|
| 8.1 | Which host is primary once Mingbird AI Studio is unified | `PLATFORM_ROLES.md` (2026-11-20) makes Linux primary and Windows the game specialist. A single unified app sits awkwardly with that split, and training plus ROCm/HIP and Unsloth work is Linux-shaped while the Windows specialties are not | Keep both roles inside one app, keep the Windows training-host question open until P6, and re-ask the owner before P6 starts |
| 8.2 | Closing the "evaluate Tauri" line in the master roadmap | The master roadmap is the owner's document | Approve the note added in P0.2, then close the line |
| 8.3 | The actual Hermes behavioural reference | Still an open input; the Full Access parity target in P0.3 is defined by behaviour that has not been pinned | Treat the Hermes reference as a P0.3 entry criterion and pin it before P0.3 acceptance |

## 9. Evidence and reproduction

The module counts in section 5 are computed from the two committed
disposition tables, not estimated. The audit tool that produced the underlying
measurements is committed at `tools/p01_audit.py`; it takes every path as an
argument and reads only.

- `docs/MERGER_INVENTORY.md` — 113 staged modules.
- `docs/MINIMAX_BRIDGE_IMPORTS.md` — 82 not-staged and dropped modules.
- `docs/LEGACY_BASELINE.md` — which contracts are confirmed, and which 39
  MiniMax contracts are stale.
- `docs/LICENSE_SECRET_AUDIT.md` — the licensing decisions and the 553-package
  dependency inventory.
- `docs/DECISIONS.md` — ADR-001 to ADR-011.
