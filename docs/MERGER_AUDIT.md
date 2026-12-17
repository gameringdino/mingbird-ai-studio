# M0 merger audit — initial inventory and local staging

## Observed source roots
- MiniMax Studio Next: `C:\AI\Projects\MiniMax-Studio-Next`; root application Python modules, React/Vite `src`, Tauri `src-tauri`, native `rust` workspace. Many historical candidates/builds, separate installed releases, runtime state and backups. No Git metadata in the root. Do not confuse candidates with installed production release.
- Mingbird Windows Phase7: `C:\AI\Projects\Mingbird-Windows-Phase7-20261115\source\replacement_app`; 72 root Python modules covering providers, model catalog, agent memory, project tasks, permissions, training, Unity/Unreal/Blender and creative workflows. Separate Linux replacement app under older OpenCode backend is another candidate, not verified current Windows production. Do not retire either.
- Native workspace: studio-core (execution, manager, typed models, store), studio-cli, studio-ui (Slint). Existing native integration tests cover queue cap/dependency, stop/resume and no-replay recovery. No claim of full permission parity.

## Isolated source candidate
`C:\AI\Projects\Mingbird-AI-Studio-Merger`: 15 Rust files (manifests, lockfile, crates and Slint); 72 Mingbird root Python reference modules; 41 selected MiniMax reference modules/tests. All staged copies checksum verified against originals; local source-audit.json records source family, relative path, bytes, SHA-256, screening state. Initial basic pattern screening found no matches in selected files; this does not establish absence of secrets or license issues. Original installations/source untouched. No runtime state, model weights, databases, backups or logs included in source selections. No code uploaded to GitHub.

## Reuse plan
- Retain Rust core/CLI/Slint as foundation; compare public IPC/worker contracts against active MiniMax source and actual Hermes behavior. Port execution, authorization and recovery before feature expansion.
- Map Mingbird providers/model library and resource coordination to P3; context/memory to P5; datasets and Unsloth/training to P6; game/creative integration to P7. Reuse algorithms and validated tests, not permanent Python UI or bridge. External training language runtimes remain supported.
- Preserve Android and existing efficiency behavior; P10 UI follows supplied roadmap.
- Pending: identify active release and reconcile candidate source, license/provenance and deeper secret review; complete functional overlap/dependency map, Rust contract and parity fixture port; full local merger and explicit source upload authorization. M0 remains open.
