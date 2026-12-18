# Backup and rollback paths

Issue: #13 (P0.1 — Merger inventory). Roadmap: [P0.1](ROADMAP.md#p01--merger-inventory).

Status: every artifact the merger work can touch has a named backup location,
a rollback procedure and a way to prove the rollback worked. Two of the paths
are inherited from the legacy applications and were already in use; three are
defined here for the first time.

## 1. The rules this document exists to enforce

1. **Nothing is destroyed.** A file that leaves the live set is *moved*, with
   its content intact, to the archive — not deleted. The legacy archive says
   exactly this: "Nothing was deleted: every file kept its content and moved
   here, so a file can come back at any time."
2. **Back up before changing the live source**, not after. The pre-change file
   goes into a dated backup directory before the new version is written.
3. **A rollback is verified, never assumed.** It counts as verified only when
   the restored artifact's SHA-256 matches the digest recorded for it *and*
   the application still starts. A file that was copied back is not a rollback
   until both are true.
4. **Migrations are reversible.** A data or state migration ships with a
   reverse path and is only accepted when the reverse path has been exercised.
5. **Preserve what cannot be rebuilt.** Installed releases, model weights,
   datasets, checkpoints, saves, user state and backups are never deleted,
   never overwritten in place, and never "cleaned up" as part of the merger.

## 2. Paths by artifact

| Artifact | Holds | Backup / archive | Rollback | Verified by |
|---|---|---|---|---|
| **MiniMax Studio Next live source** — `C:\AI\Projects\MiniMax-Studio-Next` | The running application's Python modules, its `src`, `src-tauri`, `rust` workspace and the dated candidate trees | `backups\<change-name>-<timestamp>\` inside the same root, holding the pre-change file(s). In use: `backups\agent-mailbox-20261217\managed_mcp.py` and many others | Copy the pre-change file back over the changed one | SHA-256 of the restored file equals the digest in the backup directory, and the application starts |
| **MiniMax Studio Next working copy** — `C:\AI\Projects\MiniMax-Studio-Next-work` | The version-controlled source of the live application: `app\`, `cli-studio\`, `archive\`, Git history on `master` | Git itself. Every live change is a commit; `a1b7566` is the pre-merge baseline, `ab2a159` the current head | `git revert` the commit, or restore the file from the earlier commit | `git status` clean, the restored file's SHA-256 matches the commit's blob, and the live copy still starts |
| **Modules the working copy no longer loads** | Modules and candidate folders the runtime stopped importing, moved out of the working copy's `app\` folder | `MiniMax-Studio-Next-work\archive\app\<candidate-folder>` plus `archive\README.md` | Copy the file back into the working copy's `app\` (or `cli-studio\`) and give it a caller — an archived file is not imported by anything that lives | The guard rule: **no live module may import a module that is archived here.** Re-run that check before and after the restore. **The live application was never archived**: it has no `archive\` directory, and the candidate folders it stopped importing are still present in the live tree, so for the live application the rollback is the live tree itself |
| **Installed releases** — `C:\AI\Apps\MiniMax-Studio-Next\<version>` | The packaged, installed application per version | Every version is retained on disk: `0.9.17` through `1.0.60`. `1.0.60` is current (built 2026-12-18 04:45); `1.0.59` (2026-12-17 22:04) is the previous one | Relaunch the earlier version directory. No reinstall is needed and the current release is not overwritten | The earlier version starts and the retained directory is still byte-identical to what was installed |
| **MiniMax release sources** — `…\MiniMax-Studio-Next\releases\<version>` | The per-version release payload in the application root | One directory per version, retained | Copy the release payload back | SHA-256 comparison against the retained copy |
| **Mingbird Windows Phase 7 source** — `C:\AI\Projects\Mingbird-Windows-Phase7-20261115\source\replacement_app` | 72 legacy Python modules | `backups\source-before-<change>-<date>\` — the established convention, used by at least a dozen backups already | Restore the module from the matching `source-before-…` directory | SHA-256 comparison plus the project's own language checks in `docs\language-checks.md` |
| **Mingbird Linux application** — `D:\AI\OpenCode-Unified-Backend` | The separate Linux edition | **None, and none may be created on `D:`.** It is a read-only reference | Not applicable — it is never modified | The Phase 7 project rules state it plainly: read-only reference, never modify `D:` |
| **Original OpenCode** | The application being replaced | It stays until the replacement is independently tested and explicitly approved for retirement | Not applicable — it is not touched by the merger work | The retirement condition in `PLATFORM_ROLES.md` has not been met, so it stays |
| **The merger repository** — `C:\AI\Projects\Mingbird-AI-Studio-Merger` | The native Rust/Slint baseline, the docs and the audit tool | Git. Branch `feature/p0.1-inventory`, with sibling worktrees `p01-map` and `pr110-fixes` | `git revert` the commit, or drop the worktree with `git worktree remove` | `git status` clean and the test receipts in `docs/TEST_EVIDENCE.md` still reproduce |
| **Native application state** | The native runtime database, receipts, logs, model weights and datasets | Not touched by the merger work, and not to be copied into the repository | Not applicable | The secret scan in `docs/LICENSE_SECRET_AUDIT.md` reports no state, credentials or account names in the committed tree |
| **The legacy application's own database** | MiniMax Studio Next's native state | The live application owns it | Not applicable — the merger never modifies it | Reading it is not required for any of the inventory work |

## 3. What "rollback" means in each of the three situations that actually occur

**A live source file was changed by mistake.** The file's pre-change content is
in the dated backup directory for that change. Restore that one file, compare
its SHA-256 with the backup, and start the application. If the change was also
committed in the working copy, revert the commit as well, so the live copy and
the repository agree again.

**A release went out and must be withdrawn.** The previous version is still
installed on disk. Relaunch it. Nothing is rebuilt and nothing is uninstalled,
because every release directory is retained and the current one is never
overwritten.

**A migration has to be undone.** A migration is only accepted when its
reverse path exists and has been exercised once on a copy of the data. If the
reverse path has not been exercised, the migration is not ready to ship, no
matter how good the forward path looks. The staged reference copies of the
legacy modules are themselves an example: they are a copy of the legacy
source, taken with recorded digests, so the legacy behaviour can be
reconstructed without the original tree.

## 4. Backup before changing the live source — the concrete sequence

1. Create `backups\<change-name>-<timestamp>\` in the live root.
2. Copy the file(s) about to change into it, unchanged.
3. Record the SHA-256 of each backed-up file, and of each file after the
   change.
4. Make the change.
5. Write the digests into the commit message or the change record.

Step 3 is what makes step 3 of section 1 possible: without a recorded digest,
a restore is a guess.

## 5. Verified baseline, measured 2026-12-17

These are the digests a rollback is checked against, from
`docs/LEGACY_BASELINE.md`:

| File | SHA-256 |
|---|---|
| `bridge.py` | `1F61B2A13BD000ADE7B29B7FFDDC6F2C8035301D886E64FE24E868EF033B47DA` |
| `event_dispatch.py` | `C7055F13BA6F04CA57FB2887BD85B1068409F42B17327AA70E228D0C71CDB3CB` |
| `development_command_catalog.py` | `C68CA5580BB045E1BBD1D9A87EFDD4D4963C8FC50F9ABDD7E98B4236D0B35F36` |
| `development_command_catalog_v3.py` | `E8F218D6690147B0D60796E0F6521A300831B4101BED5927E21CA64ECD3EF033` |
| `native_full_access.py` | `C908BE0B697DD74AD1FEF6F040AD01CB8B363397EDB91259E210A5748567673D` |

The live tree has no version control of its own, so these digests are the
anchor for the live application. The working copy's Git history is the anchor
for everything that is committed.

## 6. Limits of this document

- It describes where things are and how to put them back. It does not claim
  that every backup on disk has been verified restorable — that is exercised
  per change, not in advance.
- The dated candidate trees and release directories are retained by
  convention, not by a policy that guarantees their contents are complete.
- Backup and rollback cover the source and the releases. They do not cover
  model weights, datasets or user state, which are never touched by the
  merger work and are not duplicated anywhere.
- A rollback of the **new** native application is only meaningful after it
  has an installed release of its own; at the time of writing it has a
  workspace and a passing test baseline, but no shipped release.
