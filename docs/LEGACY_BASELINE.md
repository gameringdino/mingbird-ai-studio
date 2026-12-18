# Legacy baseline — active versions, provenance and behavioural contracts

Issue: #13 (P0.1 — Merger inventory). Roadmap: [P0.1](ROADMAP.md#p01--merger-inventory).

Status: MiniMax Studio Next confirmed as the active application, with its live
source and provenance chain pinned. Mingbird Windows confirmed as the active
Windows candidate, with all 72 of its staged module contracts byte-confirmed
against the live source. 39 of the 41 staged MiniMax contracts are stale after
the 2026-12-17 cleanup and are listed below as open; that set was re-measured
against the live 1.0.60 tree on 2026-12-18 and is unchanged.

Method: AST-only static reads of the live sources. No legacy code was imported,
executed or otherwise run; no live file was modified; no runtime state, model
weight, database or log was opened. The only values recorded from the live
applications are file names, byte counts, modification times, SHA-256 digests
and module docstrings.

## 1. What "confirmed" means here

A legacy module's behavioural contract is **confirmed** only when the staged
reference copy is byte-identical (SHA-256) to the file in the active source
root. Identity means the docstring, public symbols and imports recorded in
`docs/MERGER_INVENTORY.md` still describe the code that actually ships. A
module that has drifted keeps its historical map entry as a *record of the
older contract*, and must be re-confirmed against the current source before the
phase that owns it starts. This is the rule `docs/MERGER_INVENTORY.md` already
states ("each should be confirmed when its phase starts"), now applied with
measured evidence rather than assumed.

**Decision (reviewed 2026-12-17):** the drifted modules stay a separate open
list. Their entries are not rewritten in place, because a disposition written
against an older source would silently become the new "confirmed" contract.
Each one is re-confirmed when its own phase starts, and the list in section 3.2
is the checklist for that.

## 2. Active legacy application versions

### 2.1 MiniMax Studio Next — the active application

| Property | Value |
|---|---|
| Live source root | `C:\AI\Projects\MiniMax-Studio-Next` |
| Declared version (`package.json`) | `1.0.60`, name `minimax-studio-next` |
| Live layout | flat — 379 root `.py` modules, plus `src/`, `src-tauri/`, `rust/`, `dist/`, `releases/`, `state/`, `backups/` and many dated candidate trees |
| Git metadata in the live root | none |
| Authoritative working copy | `C:\AI\Projects\MiniMax-Studio-Next-work` — Git branch `master`, clean tree |
| Working copy HEAD | `bc347c9` "release: 1.0.60" |
| Working copy baseline | `a1b7566` (pre-merge baseline recorded in the local handoff) |
| Companion CLI source root | `C:\AI\Projects\MiniMax-CLI-Studio` — the 12 modules the Studio loads from the CLI project |
| Installed release | `C:\AI\Apps\MiniMax-Studio-Next\1.0.60`, built and installed 2026-12-18 04:45 |
| Previous installed release | `1.0.59` (2026-12-17 22:04) — retained, never overwritten |

**Provenance chain.** The live tree has no version control, so provenance is
reconstructed from the working copy and the deployment receipts, and every live
file is pinned by SHA-256 instead. The commits that produced the current live
source, newest first:

| Commit | Meaning | Live status |
|---|---|---|
| `bc347c9` | release: 1.0.60 | live |
| `eb4961d` | pair a phone once by scanning a code, over Tailscale HTTPS | live |
| `524d232` | move the pairing setup page off port 8443, which another service uses | live |
| `1f325d2` | show .github, .gitignore and .gitattributes under Changes | live |
| `339d273` | list files written outside the workspace under Changes | live |
| `ab2a159` | bridge children no longer inherit the request pipe | live |
| `32914ae` | release: version 1.0.59 | live |
| `c840383` | write filter reads a named path and a piped input as content | live |
| `11dde01` | a pin that protects an executable cannot be swapped by the environment | live |
| `4b7e904` | write the pending transcript change when the window has passed | live |
| `cf1eee6` | let the recovery of an uncertain reservation fire for a real run | live |

Test-only commits in between are omitted, as before: the chain records the
behavioural changes that produced the live tree, not the whole history.

Two deliberate deviations from the working copy are recorded in the local
handoff and must not be "corrected" by a blind sync: `native_worker_shell_entry.py`
is kept in its old formatting so that it stays byte-identical to its tested
snapshot, and archived dead files were **not** removed from the live app because
receipts and `recovered_worker_shell_runtime` still name some of them.

### 2.2 Mingbird Windows — the active Windows candidate

| Property | Value |
|---|---|
| Source root | `C:\AI\Projects\Mingbird-Windows-Phase7-20261115` |
| Legacy module root | `source\replacement_app` — 72 root `.py` modules |
| Declared version | `0.1.0` (`replacement_app\__init__.py`) |
| Git metadata | none |
| Launcher | `MingbirdStudio.cmd` at the project root |
| Installed release | **none** — there is no installed Mingbird application |

Mingbird Windows is active by use, but it has no installed release and no
version-control history, so its provenance is the filesystem plus the
`docs/` , `evidence/` and `isolated-acceptance/` trees beside it. The separate
Linux replacement app under the older OpenCode backend is a **different
candidate**, not the current Windows source, and stays untouched.

## 3. Contract confirmation (measured 2026-12-17)

| Family | Staged reference copies | Byte-identical to live | Drifted |
|---|---|---|---|
| Mingbird Windows | 72 | **72** | 0 |
| MiniMax Studio Next | 41 | 2 | **39** |

### 3.1 Mingbird Windows — fully confirmed

All 72 staged Mingbird copies still hash identically to the live
`replacement_app` files. Every contract in the Mingbird table of
`docs/MERGER_INVENTORY.md` therefore describes the code that is actually
present today. No Mingbird entry needs re-confirmation before its phase.

### 3.2 MiniMax Studio Next — 39 contracts stale

Only the two live-test fixtures are unchanged:

- `test_worker_followup_149_live.py`
- `test_worker_isolation_148_live.py`

The other 39 staged MiniMax copies no longer match the live source. The
following map entries in `docs/MERGER_INVENTORY.md` describe an **older**
contract and are open until re-confirmed against the current source:

`admission_broker`, `admission_preflight`, `android_shell_route`,
`approved_shell`, `beaver_provider`, `beaver_routing`, `bridge`,
`cancel_runtime`, `context_capacity`, `context_usage`, `continuation_capsule`,
`crash_recovery`, `development_shell_v3`, `efficiency_analytics`,
`efficiency_policy`, `event_dispatch`, `execution_budget_runtime`,
`execution_gate`, `external_workspace`, `first_turn_native`,
`large_context_runtime`, `test_mobile_pairing`, `test_native_full_access_146`,
`test_project_continuity`, `test_shutdown_prepare`, `test_timeout_recovery`,
`test_worker_coordination_149_live`, `timeout_recovery`, `wireless_pairing`,
`worker_assignment`, `worker_batch`, `worker_context`, `worker_control_runtime`,
`worker_coordination_runtime`, `worker_delivery_runtime`,
`worker_followup_runtime`, `worker_independent`, `worker_recovery_runtime`,
`workspace_file_delete`.

Two of these drifts are deliberate and reviewed, not regressions:
`event_dispatch.py` carries the stdin-pipe fix (`ab2a159`), and the
`development_command_catalog*` write-filter behaviour changed under `c840383`.

### 3.3 The static contract inventory is also stale

`legacy-static-contract-inventory.json` was taken against a live MiniMax root
of **359** files, all parsed. The live root now holds **379** root `.py`
modules, so 20 modules are new and the inventory predates the cleanup. It
remains accurate for Mingbird (72 files, 72 parsed). It must be regenerated
before it is used as a specification for MiniMax behavior.

## 4. Live source baseline (SHA-256)

These digests pin the files whose behavior this issue depends on. Any change
invalidates the corresponding claim until re-measured.

| File | SHA-256 |
|---|---|
| `bridge.py` | `1F61B2A13BD000ADE7B29B7FFDDC6F2C8035301D886E64FE24E868EF033B47DA` |
| `event_dispatch.py` | `C7055F13BA6F04CA57FB2887BD85B1068409F42B17327AA70E228D0C71CDB3CB` |
| `development_command_catalog.py` | `C68CA5580BB045E1BBD1D9A87EFDD4D4963C8FC50F9ABDD7E98B4236D0B35F36` |
| `development_command_catalog_v3.py` | `E8F218D6690147B0D60796E0F6521A300831B4101BED5927E21CA64ECD3EF033` |
| `native_full_access.py` | `C908BE0B697DD74AD1FEF6F040AD01CB8B363397EDB91259E210A5748567673D` |

The live `bridge.py` is **1023 lines** and imports **76** local modules; the
staged copy this issue was written against was 708 lines. The bridge import
set is therefore re-derived from the live source in
[`docs/MINIMAX_BRIDGE_IMPORTS.md`](MINIMAX_BRIDGE_IMPORTS.md), which supersedes
the 67-module list previously quoted in `docs/MERGER_INVENTORY.md`.

Re-measured on 2026-12-18 against the live 1.0.60 tree: `bridge.py` changed
with the 1.0.60 release — it gained the `resume_phone` method and the
`paired_phone` import. The other four digests are unchanged since 2026-12-17.

## 5. Confirmed and still open

**Confirmed**

- MiniMax Studio Next is the active application, version `1.0.60`, installed and
  launched, with a reconstructed provenance chain and pinned file digests.
- Mingbird Windows Phase 7 is the active Windows candidate, version `0.1.0`, and
  all 72 of its module contracts are byte-confirmed against the live source.
- The live bridge import set (76 modules) and the location of every one of
  them on disk.

**Still open**

- The 39 drifted MiniMax contracts above.
- Regenerating the MiniMax static contract inventory at the current 376-module
  live root.
- Runtime behavior of both legacy applications: no legacy code was run here, so
  nothing in this document is a runtime or live-acceptance claim.
- The actual Hermes behavioral reference, which remains an open input for the
  native port.
- Any statement about installed-application behavior beyond the installed
  release directory listing.

## 6. Reproduction

The committed tool reproduces these measurements. Every path is an argument and
nothing about the local machine is hardcoded:

```bash
python tools/p01_audit.py drift \
  --manifest <staging-root>/source-audit.json \
  --reference-root <staging-root>/reference \
  --minimax-root <studio-next-root> \
  --mingbird-root <phase7-source>/replacement_app \
  --out <output-dir>
```

It writes `drift.json` with the staged-versus-live SHA-256 comparison behind
the tables in section 3, and `bridge_imports.json` with the live bridge digests
behind section 4.
