# Mingbird AI Studio — Master Roadmap

Private unified successor to Mingbird and MiniMax Studio Next. This is the requirements baseline, not a claim that the features are implemented. Each phase remains **open / audit required** until its acceptance evidence is linked. Existing capabilities must be inventoried and reused rather than rebuilt blindly.

## Migration gates
- M0: identify active source versions, read-only manifests, behavioral contract, local isolated merger, secret/license audit, decision log and rollback plan. Never import runtime state, keys, models, private conversations or datasets.
- M1: Rust workspace, typed session/worker/event/persistence contracts, P0 vertical slice and legacy parity tests.
- M2: Rust owns backend and process lifecycle; temporary adapters clearly bounded and removed only on parity.
- M3: Slint native desktop with incremental P8 functional parity; no permanent Python bridge or React/Vite runtime. Native Windows first, Linux where compatible.
- M4: audit and port remaining features; P11 installation, migration, rollback and release acceptance.

P0 is first priority; P8 is explicitly the UI redesign. Independent phases can proceed where dependencies allow, but do not close phases ahead of verified acceptance.

## Development rules
- Preserve existing installations, weights, projects, state, evidence and rollback; use C: for new AI work. Avoid duplicate downloads, GPU driver changes and Desktop Commander configuration changes. Never publish private code or data without explicit authorization.
- Keep token usage, recomputation, redundant tool calls and testing efficient. Reuse verified evidence, batch independent operations, maintain persistent local handoffs and use maximum three workers only when useful.
- Track task state, dependency, actual implementation commit, unit/integration/live result, limitations and next action in GitHub and local records. A plan, compilation or mock is not proof of live behavior. Never bypass failing tests.
- Main is the stable baseline; develop is integration; work by isolated feature branches and review via PRs. No destructive history rewrite. Document evidence in TEST_EVIDENCE.md; use fixtures for CI. Hardware/paid-service tests run separately on authorized hardware.

## P0 — Native execution, permissions and recovery
**Status:** Open; source and parity audit required.

Inventory and freeze the production IPC, events, sessions, turns, worker reservations, command contracts and persistence. Back up the two legacy apps before changes. Implement Rust-owned admission and execution, worker queue limited globally to three active subagents, dependency scheduling, independent pause/stop/cancel/resume/retry/steer, parent notification, recovery receipts, no replay of already executed side effects, uncertain-result reconciliation, stale-lock/orphan recovery, reliable shutdown, cancellation and restart. Preserve the existing full-access functionality: broad read/write/edit/shell and developer commands without repeated approval for authorized non-destructive actions; workspace-only deletion with path and authorization enforcement; ensure child processes, shell composition, links/junctions and alternate paths cannot circumvent policy. Approvals must remain usable during an active turn. Distinguish blocked, running, failed, interrupted and complete. No arbitrary global tool timeout or Desktop Commander configuration changes.

**Acceptance gate:** Port and run fixture-based and live tests: three workers + queued/dependent worker starts; isolated workers and individual recovery; follow-up with no replay; parent timeout/restart; authorization denial and approved action; no stale reservations or false completed reports. Retain reference receipts; prior reported 6/6 coordination, 8/8 isolation, 5/5 follow-up and 30 unit tests require reproduction for Rust, not inherited status.

## P1 — Projects, threads, durable memory and migration
**Status:** Open; source and parity audit required.

Independent chats and project threads; per-thread provider/model/context/permissions/worker settings; shared project workspace, durable memory, rules, skills, decisions, roadmap and searchable artifacts. Standalone chats, archive/rename/move, search, attachments, import/export and safe deletion. Versioned transactional persistence, schema migration, backups and rollback, isolation between projects and deduplicated messages. Preserve old data; keep private chats and memory local.

**Acceptance gate:** Migration against synthetic and sanitized legacy snapshots, crash consistency, project/thread isolation, search, attachments, backup restore, independent simultaneous chats.

## P2 — Autonomous execution and roadmap orchestration
**Status:** Open; source and parity audit required.

Persistent task board and dependency graph, explicit completion criteria, parent/worker handoffs, resumable checkpoints, evidence and receipts. Prioritize outstanding tasks, use parallel workers only where useful, detect conflicts and review loops, support steer/continue without reissuing completed work. Show active/queued/blocked/deferred/failed/verified states distinctly. Track token budgets, usage, tool latency, progress and model selection per task.

**Acceptance gate:** Execute an actual multi-stage coding project, stop/restart, reconcile state, clear dependency blockers, deliver test evidence, verify no duplicate work or false success.

## P3 — Universal local/cloud providers and Hugging Face
**Status:** Open; source and parity audit required.

Model-agnostic capability adapters, not a small hardcoded model list. Reuse installed PolyStrata (first-class), Strata, Lemonade, llama-swap and llama.cpp backends; allow other OpenAI-compatible, Anthropic-compatible, Transformers, ONNX, vLLM or future engines as hardware permits. Support MiniMax M4 cloud, BeaverNet and configurable providers with explicit paid failover consent; cloud never reserves local GPU. Discover/validate model metadata, chat templates, tool parsing, structured streams, capabilities, dense/MoE/hybrid, multimodal, embedding/reranking, GGUF/safetensors/ONNX; gracefully reject unsupported features. Model registry, endpoint discovery, health, start/stop/switch, queues, streaming, cancellation, resource scheduling, model profiles and diagnostics. Integrated HF explorer with tags, licenses, search/filter, revisions, gated/private token handling, file/shard selection, resume, checksum, dedup, disk/VRAM estimates, safe downloads to C: and provenance. Reuse existing weights; no driver changes.

**Acceptance gate:** Real inference and complete tool-call/result roundtrip across multiple families and providers; native PolyStrata benchmark vs fallbacks; cold/warm/prefix/tool-resume latency, prefill and generation tok/s separately, RAM/VRAM, coding/test accuracy, cancellation and switch. Prior local trial reports need independent validation; no claim of complete Studio integration.

## P4 — Agent harness, tools, skills and review
**Status:** Open; source and parity audit required.

Capability-aware tool registry, native file/shell/edit/search/test commands, explicit browser use only when browser is relevant; never route ordinary coding commands to browser exec. MCP discovery and permissions, structured tool-call IDs and result matching, validated arguments, output limits, retries/receipts. Preserve three skill tiers and efficiencies, humanizer and optional skills. Independent local/cloud coding and reviewer roles (not tied to Qwen); bounded review, disagreements and escalation; maintain context isolation. Prompt templates and configurable harness adapters with measurable repository-level accuracy.

**Acceptance gate:** Tool fixtures for malformed/partial/multiple calls, YAML parser test, cancellation/error propagation, actual read/write/edit/build/test across coding models; reviewer catches seeded bug and delivers bounded verified review; correctly rejects browser misuse.

## P5 — Context performance, memory and inference efficiency
**Status:** Open; source and parity audit required.

Keep foreground inference responsive: asynchronous CPU tokenization, retrieval, context assembly, NVMe/model prefetch, indexing and background compaction; avoid reprocessing unchanged history using backend-supported prefix/recurrent state/KV caching, incremental prompt deltas, compatible checkpoint restore, versioned cache keys and corruption invalidation. Prefill still necessary for new tokens or cache misses; never promise elimination. Cache tool results and stable prompts safely, budget large outputs and deduplicate, preserve recall and citations, compact proactively with verified frontier/summary integrity and a fresh tail. Inspect model-specific batch sizing, GPU offload, MoE routing/expert placement, HIP/Vulkan, KV quantization and speculative decoding where compatible; no unsafe assumptions about BasinKV or other techniques. Schedule training/downloads around interactive work. Measure actual context length, 64K default for suitable smaller models, 128K/256K only where tested, user configurable.

**Acceptance gate:** Measure actual cold/warm TTFT, prompt ingestion tokens/s, generation tokens/s, cache-hit ratio, tool-resume latency, recall/compaction quality, RAM/VRAM/CPU, sustained long-context responsiveness and recovery on RX 6700 XT 12GB / 5800X / 64GB; compare with existing PolyStrata baseline. No regressions in correctness or tool execution.

## P6 — Datasets, Unsloth and model fine-tuning
**Status:** Open; source and parity audit required.

Dataset studio: HF discovery/import, JSONL/CSV/Parquet/text and supported multimodal formats, versioned datasets, splits, schema checks, dedup, licenses, provenance, private-data redaction, generation/review/quality, reproducible evaluations. Unsloth and adapter-based training via compatible external Python/WSL/Linux/container toolchains; PyTorch, Transformers, TRL/PEFT, LoRA/QLoRA/SFT/DPO and other training methods only with verified support. Full parameter presets (precision, rank, LR, steps, batch, accumulation, scheduler, sequence length, optimizer, seed, checkpoints), resource preflight and OOM recovery. Persistent training job queue, pause/stop/resume, checkpoints, metrics, loss and hardware telemetry. Export adapter, merged weights and supported GGUF/safetensors quantization into local model registry without overwriting original. No dataset/model publishing unless authorized.

**Acceptance gate:** Real small training job on supported environment, reproducible evaluation before/after, checkpoint resume, exported model inference; document actual AMD/ROCm/HIP and native Windows/WSL limitations rather than fake success.

## P7 — Development and creative studio
**Status:** Open; source and parity audit required.

Integrate Unity, Unreal and Blender with independent projects, native editor detection, authorized local automation, build/test/run, scene and asset workflows, export pipelines and job logs. Support code repositories, Git diff/branch/commit workflows, workspace selection, documents, research, web app/creative artifact generation and scheduling. Keep game saves and mods isolated and protected; no automatic push/release.

**Acceptance gate:** Build and test real isolated sample projects, verify export and editor connectivity, recover failed jobs, verify Git diffs and workspace isolation.

## P8 — Native desktop UI redesign
**Status:** Open; source and parity audit required.

Native Slint desktop, original visual identity with Hermes-inspired functional organization and usability. Chat and projects organized around threads, standalone chats and workspace selection; native model picker, Tab completion for commands/files where available, Enter to send and multiline shortcut, suggestions and history. Sequential streaming answer, provider-exposed reasoning summaries/text only when offered, expandable tool calls with arguments/results/status, file diffs and live worker activity; no invented hidden reasoning. Independent worker controls, inline approvals while running, interruption recovery and clear error/continue UX. Roadmap/task board, local model/HF explorer, datasets/training, developer/creative, skills, settings, remote and resource views. Responsive rendering, virtualized history, keyboard access, DPI, accessible contrast and readable boards. Keep existing efficiency and behavior; do not reproduce a proprietary interface pixel-for-pixel.

**Acceptance gate:** Manual native Windows UI and accessibility acceptance, real streaming and tool failure/recovery, tabs/keyboard, worker and approval interactions, long histories without freezing. Verify parity before replacing React/Vite or old app.

## P9 — Android and secure remote studio
**Status:** Open; source and parity audit required.

Preserve existing paired Android companion; secure authenticated pairing via existing network/Tailscale options, scoped token/certificate, reconnection and offline synchronization with dedup. View and steer chats, roadmaps, workers, approvals, model/training/download jobs and diagnostics; no unrestricted remote shell. Integrate android devices, install-test, launch-test, logs, performance, battery through worker/workspace authorization with emulator-targeted test isolation; protect physical phone saves.

**Acceptance gate:** Pair on actual phone and isolated emulator, verify secure reconnect, permissions and offline/duplicate-event handling; install and run test APK, collect log/performance/battery evidence without modifying private phone data.

## P10 — System acceptance, security and performance
**Status:** Open; source and parity audit required.

End-to-end P0–P9 validation on Windows first, Linux where supported; threat model and authorization tests, credential vault, safe network/provider routing, sanitization of logs, artifact integrity, backup restore and fault injection. Benchmark CPU/GPU/RAM, context, cache, latency, startup and UI with repeatable fixtures. Reconcile every known failure and regression; assess licensing, dependency and supply-chain risks. CI synthetic tests separate from hardware/provider live tests; no private prompt/log upload, no paid jobs without approval.

**Acceptance gate:** Record actual commands, versioned evidence, exit codes, test cases and measured deltas; fail on regression and unavailable mandatory gates. Security and migration reviews before release.

## P11 — Unified native release and migration
**Status:** Open; source and parity audit required.

Native Rust workspace and Slint shipping application; Rust owns runtime, IPC, persistence and process lifecycle. Remove temporary Python/JS bridge/UI only when every equivalent capability passes; external Python training integrations are allowed as isolated adapters. Package signed/verified builds where possible, installer, versioned updates, rollback, shortcuts, data migrations, configuration and model preservation. Preserve both MiniMax Studio and Mingbird/OpenCode until replacement tested. Private repository, no release or publish without authorization.

**Acceptance gate:** Install and validate on a clean test profile; production update and rollback rehearsal; import existing local state without loss, verify native backend/no legacy bridge dependency, all required phases accepted, release checklist and user acceptance.

## Definition of done
Verified source commit, precise acceptance results, no silent dropped requirement, regression and rollback evidence, documented limitations, reproducible clean setup. Unavailable tests remain explicitly outstanding.
