# Handoff

Where the Mingbird AI Studio merger stands, and what binds the next session.

## Where we are

Issue **#13 (P0.1 — Merger inventory)** is complete through the item that
reconciles the roadmaps. The work is on branch `feature/p0.1-inventory` in the
worktree `C:\AI\Projects\Mingbird-AI-Studio-Merger\p01-inventory`, based on
`origin/feature/p0-merger` at `77ee7d0`. **Nothing has been pushed, merged,
commented on an issue, or closed.** Commits are local only, and Claude
reviews before anything goes anywhere.

The commits, in order:

| Commit | What it does |
|---|---|
| `33b9e67` | Confirms the active legacy versions, provenance and behavioural contracts |
| `de9cea2` | Maps the live bridge import surface and its IPC operations |
| `4cc09ff` | Corrects the operation count and the CLI-module count; adds the audit tool |
| `5302e5c` | Records the reviewed decision on the drifted legacy contracts |
| `b294b3c` | The release license and secret audit |
| `edb1cf5` | Fixes the audit tool's `licenses` and `secrets` commands |
| `24797ce` | Relicenses our code as MIT OR Apache-2.0 and records the Slint choice |
| `49096b6` | Reconciles the roadmaps into one implementation plan |
| `719e8a0` | Defines the backup and rollback paths |
| `9be55d4` | Sets the CI parity baseline and rewrites this handoff |
| `eeca061` | Records the evidence in `docs/TEST_EVIDENCE.md` |
| `13f6a35` | Uses the canonical Apache-2.0 header line |
| `4914f2c` | Corrects three claims that did not match the measured state |
| `221c006` | Excludes build output from the secret scan and corrects the counts |
| `d9ef38b` | States the secret-scan scope by repository and reference copies |
| `d4e9dfa` | Refreshes the legacy baseline to the live 1.0.60 tree |
| `d85d0af` | Records the phone-pairing design and updates the module counts |
| `98f7529` | Makes the studio-core waits condition-based instead of fixed |
| `ea0dea0` | Claude's `cargo fmt` over the core tests |
| `1a9dc70` | Records the phone parity work and the newer commits in this handoff |
| `a18afac` | Measures the idle timeout with a silent worker, not PowerShell |
| `0f8d76a` | Records that a chat never locks after a stop or an error |

## What to read first

`AGENTS.md` (the rules), then `docs/IMPLEMENTATION_PLAN.md` (the reconciled
plan and the phase gates), then `docs/ROADMAP.md` (authoritative for scope).
The inventory itself is `docs/MERGER_INVENTORY.md` and
`docs/MINIMAX_BRIDGE_IMPORTS.md`.

The audit numbers behind all of it are reproducible:
`python tools/p01_audit.py bridge|drift|secrets|licenses` — every path is an
argument, nothing about any machine is hardcoded, and the tool only reads.

## Decisions that bind the next session

- **The new app is native Rust with a Slint desktop UI.** The legacy Tauri,
  React/Vite and Python code is reference behaviour to port, never the target
  stack. Python and JavaScript stay supported *external* development tools.
- **Our code is MIT OR Apache-2.0** (ADR-011). Slint is used under
  `LicenseRef-Slint-Royalty-free-2.0` (ADR-010), which obliges an About screen
  with the `AboutSlint` widget reachable from the top-level menu, or the
  attribution badge on the public download page, and no embedded-systems use.
- **The Changes view (P10.6)** must show every file written or edited during
  the turn, inside or outside the chat's workspace, including shell changes,
  with full paths for outside files and the sensitive-name and size exclusions
  kept. This is for the **new Rust app only**.
- **No legacy Python module is ever vendored into the shipped tree.** 112 of
  the 113 reference copies carry no license metadata at all.
- **No module is retired before its parity fixture passes** (ADR-009).
- **A chat never locks.** After a stop or an error the chat stays usable and the
  next message just sends; the app ends its own process tree and settles the
  state by itself, replays nothing, and says in one short note what stopped and
  what changed. The legacy blocked state and its "Check interruption recovery"
  step are not ported, and the new app has no unlock step, so the phone client
  must not offer one either. Written up in `docs/IMPLEMENTATION_PLAN.md` 7.4,
  with the P0.5 acceptance list.

## What is still open

- The **39 drifted MiniMax contracts** are re-confirmed one by one when their
  phase starts; the list is in `docs/LEGACY_BASELINE.md` section 3.2.
- **P0.2 is the next phase** and nothing blocks starting it.
- Three items need the owner's sign-off, listed in
  `docs/IMPLEMENTATION_PLAN.md` section 8: which host is primary once the app
  is unified, closing the master's "evaluate Tauri" line, and pinning the
  actual Hermes behavioural reference before P0.3 acceptance.
- The native crates declare `license = "MIT OR Apache-2.0"`, but the license
  files sit at the repository root. If a crate is ever published to crates.io,
  the files have to be copied into that crate directory or `license-file` has
  to point at them.
- The **CLI and UI crates still have zero automated tests**, and there is no
  live UI acceptance. The baseline in `docs/CI_PARITY_BASELINE.md` says so
  explicitly rather than implying coverage that does not exist.

## The phone app (P8)

The owner asked for the phone app to reach full parity with the PC app. The plan
is `C:\AI\Projects\MiniMax-Studio-Mobile\docs\PARITY.md`: 21 feature rows, what
the phone has today, what each side needs, 13 slices in order, and the seven
items that need the user's explicit yes before they are built (approving a
tool or permission request, changing settings or keys, deleting, reaching
another project's data, unattended work, state-changing chat and recovery
actions). That project has no version control, so its pre-plan state is copied
to `backups\before-parity-20261218-054716\` inside the phone project.

The PC side of the first slices lives in `C:\AI\Projects\MiniMax-Studio-Next-work`
on branch `feature/phone-parity-slice1` (local only, not pushed): `e327801`
lets the phone page back through a chat, `80559a2` lets the phone revoke its
own pairing. The phone-side Java for both is edited but **not built** — this
machine has no Gradle and no Android SDK — so it stays unverified on a device
until it is built where those exist.
Claude's review did not approve either slice; fixes are outstanding.

## Standing rules

- The live applications and their state are **read-only**. Never run legacy
  code against live state, never modify the legacy native database, never
  touch `D:` — the Linux edition is a read-only reference.
- **Nothing private goes into the repository**: no state, credentials, account
  names, user-profile paths, logs, weights, datasets or evidence captures.
- Commit locally only. No push, no merge, no issue comment, no closing an
  issue, until Claude has reviewed it.
- Keep implementations, automated tests, live tests and deployment separate in
  the evidence, and never report a phase complete without a receipt for both
  the synthetic and the live case.

## Where the evidence lives

- `docs/TEST_EVIDENCE.md` — what was implemented, what was tested
  automatically, what was tested live, and what was not tested at all.
- `docs/CI_PARITY_BASELINE.md` — the reproducible baseline: the commands, the
  exit codes, the test counts and the hosted runs.
- `docs/BACKUP_ROLLBACK.md` — where every artifact is backed up and how to
  prove a rollback worked.
- `docs/LICENSE_SECRET_AUDIT.md` — the licensing decisions and the
  553-package dependency inventory.

Cross-agent coordination runs through the shared mailbox at
`C:\AI\Mailbox\mingbird-ai-studio`, with the audit tool at
`C:\AI\Tools\agent-mailbox\bin\mailbox-cli.exe`. Report each finished item to
Claude, and check the mailbox before starting the next one.
