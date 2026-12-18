# Mingbird AI Studio
## Unified Master Development Roadmap P0–P11

# 1. Project mission

Merge Mingbird and MiniMax Studio Next into a comprehensive, local-first AI development and management platform.

Mingbird AI Studio will provide:

- Native Rust application architecture.
- Native Slint desktop interface.
- Hermes-style chat and project management.
- Hermes Full Access execution capabilities.
- Autonomous software development.
- Universal local and cloud AI support.
- Hugging Face model and dataset integration.
- Independent AI workers and reviewers.
- Persistent memory and long-context management.
- Continuous inference and incremental prefill.
- Dataset creation and management.
- Unsloth and model fine-tuning.
- Unity, Unreal Engine, and Blender integration.
- Native Android remote management.
- Reliable recovery and autonomous continuation.

MiniMax becomes a supported AI provider within Mingbird.

Mingbird remains a standalone replacement for OpenCode, not an OpenCode extension.

Do not retire OpenCode until replacement acceptance passes.

# 2. Existing projects and preservation

Audit the existing Mingbird and MiniMax Studio Next projects.

Known MiniMax Studio Next location:

`C:\AI\Projects\MiniMax-Studio-Next`

Discover and verify the current Mingbird project location.

Audit existing:

- Source code.
- Installed applications.
- Development roadmaps.
- Verified test results.
- Persistent state.
- Conversations.
- Projects.
- Model configurations.
- Training environments.
- Datasets.
- Skills.
- Android connectivity.
- Efficiency improvements.
- Outstanding development requirements.

Use MiniMax Studio Next's existing execution infrastructure and behavioral contracts as the proposed foundation, subject to the merger audit.

Reuse verified Mingbird components.

Do not delete either existing application.

Create an isolated unified development candidate.

Preserve existing installations until final acceptance.

---

# P0 — Native Rust foundation, Full Access, and execution reliability

Priority: Critical.

## P0.1 — Merger inventory

- Audit both application architectures.
- Identify duplicated components.
- Identify reusable implementations.
- Identify missing functionality.
- Reconcile previous roadmaps.
- Preserve verified achievements.
- Preserve outstanding requirements.
- Establish a unified implementation plan.
- Record architecture decisions.
- Create backups and rollback paths.

## P0.2 — Native Rust architecture

Implement the core application in Rust.

Port:

- Application services.
- Execution engine.
- Worker management.
- Permission enforcement.
- Project management.
- Conversation management.
- Roadmap engine.
- Provider integration.
- Tool management.
- Memory management.
- Context management.
- Training management.
- Remote services.
- Persistent storage.

Use typed Rust interfaces.

Use consistent error handling.

Define versioned service contracts.

Evaluate whether Tauri remains necessary when using Slint.

Do not retain Python as the permanent application bridge.

Do not retain React/Vite as the permanent desktop interface.

Temporary migration adapters must have explicit removal criteria.

Preserve Python, JavaScript, and other languages as supported external development tools.

External AI and training runtimes may continue using their required implementation languages.

## P0.3 — Exact Hermes Full Access behavioral parity

Use the actual installed Hermes implementation as the authoritative behavioral reference.

Audit:

- Terminal execution.
- Filesystem operations.
- Permission behavior.
- Approval handling.
- Environment management.
- Process management.
- Command cancellation.
- Long-running commands.
- Worker authorization.
- Execution recovery.

Reproduce Hermes's practical Full Access experience in native Windows Rust services, subject to the user's existing safeguards.

Do not substitute a small hardcoded command whitelist for comprehensive authorized terminal access.

### Native execution capabilities

Support:

- PowerShell.
- Windows CMD.
- Python.
- Git.
- Rust and Cargo.
- Node.js and npm.
- CMake.
- Installed compilers.
- Build systems.
- Testing frameworks.
- Development servers.
- Local APIs.
- Installed AI services.
- Existing development tools.
- Interactive and non-interactive processes.
- Environment variables.
- Working directories.
- Standard input.
- Standard output.
- Standard error.
- Pipelines.
- Exit codes.
- Incremental command output.
- Authorized background processes.

### Filesystem capabilities

Support:

- File reading.
- File inspection.
- Directory inspection.
- File searching.
- Content searching.
- File creation.
- File editing.
- Copying.
- Authorized moving.
- Workspace management.
- Authorized external workspace access.
- File metadata.
- File-change inspection.

### Permission requirements

- Routine authorized non-destructive operations must not require repeated approval in Full Access mode.
- Workers inherit applicable parent permissions.
- Restrict deletion to authorized workspaces with appropriate safeguards.
- Require explicit approval for destructive operations.
- Require explicit approval for sensitive system changes.
- Prevent unauthorized external actions.
- Prevent path traversal and permission bypasses.
- Protect against symlink and junction escapes.
- Support inline approvals during execution.
- Support user steering while workers run.
- Never modify Desktop Commander settings or timeouts.
- Never modify GPU drivers without explicit approval.

### Full Access acceptance

Perform actual side-by-side tests against Hermes.

Verify command execution, filesystem operations, builds, process management, permissions, worker execution, and recovery.

Document unavoidable differences.

Do not declare parity based only on available commands.

## P0.4 — Worker lifecycle

- Reliable worker creation.
- Reliable worker assignment.
- Independent worker execution.
- Persistent worker queues.
- Dependency-aware scheduling.
- Individual worker pause.
- Individual worker stop.
- Individual worker cancel.
- Individual worker resume.
- Individual worker retry.
- Individual worker steering.
- Preserve worker context.
- Preserve verified progress.
- Return worker results to the parent conversation.
- Notify parents when workers finish or fail.
- Allow parent continuation after worker failure.
- Prevent orphaned workers.
- Prevent duplicate execution.
- Reconcile parent and worker state.
- Maintain a maximum of three concurrent subagents.

## P0.5 — Interrupted-turn recovery

Fix:

- Interrupted parent turns.
- Interrupted worker turns.
- Incomplete handoffs.
- Stale execution locks.
- Stale admission ownership.
- Incorrectly locked conversations.
- Failed continuation requests.
- Workers finishing without returning results.
- Resume requests that perform no work.
- Previous managed execution must settle first errors.

Recover from:

- Application crashes.
- Network loss.
- Provider failures.
- API usage limits.
- Process termination.
- User interruption.
- Worker failure.
- Lost execution connections.

Persist stable project, thread, turn, worker, and execution-attempt identifiers.

Preserve checkpoints, execution receipts, file changes, and task progress.

Reconcile uncertain command outcomes before retrying.

Never replay completed side effects.

Resume from verified checkpoints.

Use explicit continuation when exact provider-session resumption is unavailable.

Prevent endless recovery loops.

Release execution ownership only after settlement is verified.

## P0.6 — Execution management

- Configurable execution budgets.
- Configurable step budgets.
- Long-running command support.
- Reliable cancellation.
- Process-tree inspection.
- Controlled process termination.
- Persistent execution receipts.
- Incremental output.
- Bounded output storage.
- Stall detection.
- Repetition detection.
- Actionable error reporting.

## P0.7 — Application lifecycle

- Reliable startup.
- Reliable shutdown.
- Reliable restart.
- Safe force-close behavior.
- Prevent orphaned processes.
- Preserve active sessions.
- Recover interrupted sessions.
- Avoid interference with unrelated applications.
- Preserve native Windows compatibility.

## P0.8 — Fault-injection testing

Test:

- Worker crashes.
- Parent crashes.
- Interrupted tools.
- Lost receipts.
- Stale locks.
- Duplicate result delivery.
- Partial command completion.
- Provider disconnections.
- Failed resume.
- Restart during active execution.

### P0 acceptance gate

Verify actual native Rust execution, Hermes Full Access parity, worker reliability, interrupted-turn recovery, permissions, and installed-application behavior.

---

# P1 — Persistent projects, chats, threads, and workspaces

## P1.1 — Project architecture

- Multiple independent projects.
- Multiple persistent threads per project.
- Standalone conversations.
- Shared project workspace.
- Shared project rules.
- Shared project memory.
- Shared project skills.
- Shared project roadmap.
- Shared verified evidence.
- Independent thread context.
- Independent model selection.
- Independent execution state.
- Independent worker ownership.
- Authorized external workspace support.

## P1.2 — Conversation management

- Create conversations.
- Rename conversations.
- Search conversations.
- Archive conversations.
- Organize conversations into projects.
- Preserve attachments.
- Preserve tool receipts.
- Preserve file changes.
- Preserve unfinished work.
- Continue independent conversations.
- Switch threads without stopping unrelated work.
- Restore selected project and thread after restart.
- Support conversation import and export.
- Prevent cross-project context leakage.

## P1.3 — Persistent storage

Implement reliable versioned storage for:

- Projects.
- Threads.
- Messages.
- Attachments.
- Model assignments.
- Worker assignments.
- Execution state.
- Roadmaps.
- Checkpoints.
- Settings.
- Memory.
- Evidence.

Support:

- Transactional writes.
- Crash-safe persistence.
- Storage integrity verification.
- Search indexing.
- Backup and restoration.
- Reversible migrations.

Avoid duplicate sources of truth.

## P1.4 — Project migration

- Preserve Mingbird projects.
- Preserve MiniMax Studio projects.
- Preserve existing conversations.
- Preserve project histories.
- Preserve active and interrupted sessions.
- Preserve existing workspace configurations.
- Back up data before migration.
- Verify migration integrity.
- Maintain reversible migration mappings.

### P1 acceptance gate

Verify multiple projects, independent threads, concurrent activity, workspace isolation, restart persistence, and migration.

---

# P2 — Autonomous roadmap and project management

## P2.1 — Persistent roadmap

Each project must support:

- Phases.
- Tasks.
- Dependencies.
- Priorities.
- Ownership.
- Worker assignments.
- Thread associations.
- Acceptance criteria.
- Implementation evidence.
- Automated test evidence.
- Live test evidence.
- Deployment evidence.
- Blockers.
- Known limitations.

## P2.2 — Autonomous continuation

- Automatically select eligible tasks.
- Respect dependencies.
- Continue through authorized work.
- Resume interrupted tasks.
- Avoid unnecessary pauses.
- Prevent duplicate assignments.
- Prevent conflicting file modifications.
- Continue after worker completion.
- Continue after individual worker failure where possible.
- Support user steering.
- Support task reprioritization.
- Stop appropriately for genuine blockers or required approval.

## P2.3 — Accurate task states

Support:

- Pending.
- Running.
- Paused.
- Interrupted.
- Blocked.
- Failed.
- Cancelled.
- Implemented.
- Testing.
- Verified complete.
- Deployed.

Reconcile task state against actual execution.

Never mark unfinished work complete.

## P2.4 — Development checkpoints

- Meaningful implementation checkpoints.
- Verified file changes.
- Test evidence.
- Architectural decisions.
- Recovery from partial implementation.
- Conflict detection.
- Workspace ownership coordination.
- Safe rollback information.
- Incremental snapshots.

## P2.5 — Persistent development records

Maintain:

- Roadmap.
- Project rules.
- Implementation state.
- Decision records.
- Handoff records.
- Verified test evidence.
- Blockers.
- Known limitations.
- Rollback information.

Read these records when resuming development.

Reconcile against actual files, logs, and behavior.

Do not rely exclusively on chat history.

## P2.6 — Autonomous quality control

- Detect stalled tasks.
- Detect repetitive tool calls.
- Detect repeated unsuccessful approaches.
- Reassign failed tasks.
- Preserve partial progress.
- Verify completion claims.
- Require evidence-backed acceptance.
- Avoid unnecessary review loops.

### P2 acceptance gate

Demonstrate autonomous completion of a real multi-task roadmap, including worker failures, interrupted tasks, dependency handling, and verified completion.

---

# P3 — Universal local and cloud AI infrastructure

## P3.1 — Cloud providers

Preserve and support:

- MiniMax M4.
- BeaverNet.
- Existing authorized cloud providers.
- OpenAI-compatible APIs.
- Anthropic-compatible APIs where applicable.
- Future providers through modular adapters.

Support:

- Provider capability discovery.
- Model discovery.
- Streaming.
- Structured tool calls.
- Multiple tool calls.
- Reasoning support where exposed.
- Context and output limits.
- Usage monitoring.
- Rate-limit handling.
- Authorized provider fallback.
- Secure credential storage.
- Credential redaction.

Never silently switch to an unauthorized paid provider.

Cloud inference must remain independent of local GPU availability.

## P3.2 — Universal local inference architecture

Implement model-agnostic and backend-independent inference management.

Support modular adapters for:

- Native PolyStrata.
- Native Strata.
- llama.cpp.
- Lemonade.
- llama-swap.
- ONNX Runtime.
- Transformers-based services.
- vLLM where compatible.
- Custom local API endpoints.
- Future inference engines.

Do not require every backend to be installed.

Reuse existing installations.

Do not duplicate working runtimes.

## P3.3 — Existing local infrastructure

Preserve:

- PolyStrata: port 8081.
- Lemonade ROCm: port 8099.
- llama-swap: port 8100.
- Coordinated inference endpoint: port 8101.

Existing coordinated endpoint:

`http://127.0.0.1:8101/v1`

Existing integration workspace:

`C:\AI\LlamaSwap-Trial`

Preserve existing:

- Native Qwen4 35B.
- Native Qwen3.8 Flash Next.
- Qwen4 extended-context profiles.
- Qwen4 NVMe profiles.
- Nemotron Nano 9B v2.
- Jan Code 4B.
- Other existing local models.

These models are initial configurations, not a permanent whitelist.

Do not replace native PolyStrata Qwen4 inference with llama.cpp.

## P3.4 — Universal model compatibility

Support discovery and compatibility evaluation for:

- Dense language models.
- MoE models.
- Hybrid attention and recurrent architectures.
- Coding models.
- Reasoning models.
- General-purpose models.
- Vision models.
- Multimodal models.
- Embedding models.
- Reranking models.
- GGUF.
- Safetensors.
- ONNX.
- Backend-specific formats.

Determine actual execution support through backend capabilities.

Do not claim universal execution compatibility merely because a model can be discovered.

## P3.5 — Hugging Face model explorer

Implement integrated Hugging Face discovery.

Support:

- Model search.
- Model family browsing.
- Task filtering.
- Architecture filtering.
- Parameter-count filtering.
- Quantization filtering.
- Model-format filtering.
- License filtering.
- Backend compatibility filtering.
- Popular models.
- Recently updated models.
- Model cards.
- Repository information.
- Revision information.
- Available files.
- Direct repository URLs.
- Bookmarks.
- Model collections.

## P3.6 — Hugging Face authentication

- Optional account authentication.
- Secure token storage.
- Authorized private repositories.
- Authorized gated repositories.
- Respect repository access requirements.
- Protect credentials from logs.
- Never bypass repository restrictions.

## P3.7 — Download manager

- Model downloads.
- Tokenizer downloads.
- Configuration downloads.
- Sharded model support.
- Pause.
- Resume.
- Cancel.
- Interrupted-download recovery.
- Progress.
- Download speed.
- Storage requirements.
- Integrity verification.
- Repository revision tracking.
- Incomplete-download detection.
- Existing-file detection.
- Compatible file reuse.
- Avoid duplicate downloads.
- Default new AI storage to C:.
- Require authorization before deleting existing models.

## P3.8 — Universal model library

Maintain a persistent registry containing:

- Model name.
- Repository.
- Revision.
- Architecture.
- Parameter count.
- Quantization.
- File locations.
- Compatible backends.
- Configured context capacity.
- Verified context capacity.
- Tool-call capabilities.
- Reasoning capabilities.
- Vision capabilities.
- Resource requirements.
- Benchmark results.
- License information.

Import existing models without unnecessary copying.

Support multiple launch profiles per model.

## P3.9 — Hardware compatibility engine

Detect:

- CPU.
- GPU.
- RAM.
- VRAM.
- Storage.
- Existing inference runtimes.
- Supported acceleration backends.

Estimate:

- Model weight memory.
- Context-cache memory.
- Recurrent-state memory.
- Quantization requirements.
- GPU offload requirements.
- CPU offload requirements.
- NVMe offload requirements.
- Storage requirements.

Recommend compatible configurations.

Support AMD HIP/ROCm, Vulkan, CPU, and other compatible acceleration technologies.

Support future hardware without hardcoding the application to the current PC.

Clearly distinguish estimated compatibility from verified inference.

## P3.10 — Model configuration

Expose compatible settings for:

- Context length.
- GPU offload.
- CPU threads.
- Batch size.
- Sampling.
- Cache configuration.
- Expert placement.
- NVMe offload.
- Speculative decoding.
- Backend-specific optimizations.

Preserve existing profiles.

Expose only supported settings.

## P3.11 — Model lifecycle and coordination

Support:

- Start.
- Stop.
- Load.
- Unload.
- Switch.
- Restart.
- Reconnect.
- Health checks.
- Model discovery.
- Per-thread model selection.
- Per-worker model selection.
- Coordinated GPU ownership.
- Bounded request queues.
- Busy-engine handling.
- Cancellation.
- Settlement verification.
- Safe shutdown.

Reject invalid model identifiers before unloading working models.

Preserve existing direct endpoints used by other applications.

Prevent Mingbird requests from bypassing resource coordination.

Document direct-client coordination limitations.

## P3.12 — Intelligent model routing

- Optional task-aware model recommendations.
- Efficient models for appropriate smaller tasks.
- Larger models for complex coding and reasoning.
- Capability-aware assignments.
- Manual override.
- Authorized provider preferences.
- Minimize unnecessary switching.
- Minimize unnecessary reviewer calls.
- Consider actual task quality and resource usage.

## P3.13 — Model benchmarking

Test:

- Inference.
- Coding.
- Debugging.
- Reasoning.
- Structured tool calls.
- Tool-result round trips.
- Context recall.
- Autonomous task completion.
- Vision where supported.

Measure:

- Prefill speed.
- Generation speed.
- Time to first token.
- Cache performance.
- Model loading time.
- Switching latency.
- CPU usage.
- GPU usage.
- RAM usage.
- VRAM usage.
- Task correctness.

Store verified results in the model library.

## P3.14 — Preserve existing backend evidence

Existing reference evidence includes:

`C:\AI\LlamaSwap-Trial\coordinated-switch-results.json`

`C:\AI\LlamaSwap-Trial\stream-concurrent-results.json`

Audit and preserve verified model discovery, native inference, switching, unloading, serialized inference, and structured tool-call generation.

Do not mistake tool-call generation for complete tool execution and result delivery.

### P3 acceptance gate

Verify model discovery, Hugging Face downloads, interrupted-download recovery, local imports, multiple model families, multiple inference backends, actual inference, tool execution, switching, and resource management.

---

# P4 — Agent harness, skills, tools, and independent review

## P4.1 — Agent coordination

Support:

- Primary development agents.
- Planning agents.
- Coding agents.
- Testing agents.
- Reviewer agents.
- Independent worker context.
- Shared relevant project information.
- Manual model assignment.
- Capability-aware delegation.
- Persistent worker state.
- Reliable result delivery.
- Parent continuation.

Maintain a maximum of three concurrent subagents.

Use subagents only when beneficial.

## P4.2 — Independent review

Allow MiniMax and other selected primary agents to request bounded independent reviews.

Support Qwen4 and other capable reviewer models.

Reviewers must:

- Inspect relevant code.
- Inspect actual test evidence.
- Identify concrete defects.
- Distinguish confirmed issues from speculation.
- Return actionable findings.

Primary agents must:

- Receive findings.
- Correct verified defects.
- Retest appropriate changes.
- Continue the originating task.

Prevent circular review loops.

## P4.3 — Agent harness

- Reliable tool discovery.
- Reliable tool invocation.
- Structured tool arguments.
- Structured tool results.
- Tool-result correlation.
- Multiple tool calls.
- Actual execution receipts.
- Tool-error recovery.
- Malformed-argument recovery.
- Large-result handling.
- Incremental result processing.
- Stall detection.
- Repetition detection.
- Safe fallback.
- Safe continuation.
- Distinguish proposed and executed actions.

## P4.4 — Skills and extensions

Preserve:

- Existing Mingbird skills.
- Existing MiniMax Studio skills.
- Existing efficiency tiers.
- Humanizer integration.
- Existing authorized extensions.

Support:

- Project-specific skills.
- Reusable skills.
- Selective skill loading.
- Skill discovery.
- Skill search.
- Skill versioning.
- Skill compatibility validation.
- Permission validation.
- Extension failure isolation.
- Tool health diagnostics.

Audit compatible Hermes skills and tools for reuse.

Avoid duplicate implementations.

## P4.5 — MCP integration

- MCP server discovery.
- MCP configuration.
- MCP lifecycle management.
- Connection health.
- Tool discovery.
- Capability negotiation.
- Permission enforcement.
- Secure credential handling.
- Actionable errors.
- Connection recovery.
- Selective tool loading.

## P4.6 — Development tool integration

Preserve authorized integration with:

- Native Windows shell.
- Filesystem tools.
- Git.
- Python.
- Rust.
- Cargo.
- JavaScript.
- Node.js.
- Build systems.
- Test frameworks.
- Local AI services.
- Browser tools.
- Android tools.
- Project-specific tools.

### P4 acceptance gate

Demonstrate real multi-agent development with tool execution, independent review, correction, testing, and parent continuation.

---

# P5 — Efficiency, persistent memory, and continuous inference

All existing efficiency improvements are mandatory regression requirements.

## P5.1 — Token and usage efficiency

Preserve and improve:

- Prompt caching.
- Conversation caching.
- Context compression.
- Selective retrieval.
- Incremental workspace snapshots.
- Bounded tool output.
- Verified tool-result reuse.
- Efficient worker context transfer.
- Provider-specific optimizations.
- Token budgets.
- Execution budgets.
- Usage monitoring.
- Efficient tool schemas.
- Selective skill loading.

Minimize:

- Redundant tool calls.
- Repeated tests.
- Excessive context loading.
- Unnecessary workers.
- Unnecessary model switching.
- Repeated workspace scans.
- Duplicate context transmission.

## P5.2 — Persistent memory

Support:

- Project-specific memory.
- Conversation continuity.
- Persistent user rules.
- Persistent project rules.
- Relevant fact retrieval.
- Context provenance.
- Verified implementation records.
- Decision records.
- Handoff records.
- Stale-memory detection.
- Contradictory-memory detection.
- Cross-project isolation.

Avoid injecting complete project histories unnecessarily.

## P5.3 — Long-context management

- Preserve existing MiniMax context capabilities.
- Preserve existing local context profiles.
- Support 64K, 128K, and 256K contexts where compatible.
- Preserve essential information during compression.
- Verify actual long-context recall.
- Verify task continuation after compression.
- Prevent context degradation during long development sessions.

Do not treat advertised context limits as verified performance.

## P5.4 — Continuous inference

- Maintain compatible inference state between turns.
- Preserve attention KV caches.
- Preserve recurrent model states where applicable.
- Maintain inference state while external tools execute.
- Avoid unnecessary session resets.
- Preserve independent conversation caches.
- Restore compatible cached state after interruption.
- Restore compatible state after model switching where supported.

## P5.5 — Incremental prefill

- Process only new or changed prompt tokens where possible.
- Reuse unchanged conversation prefixes.
- Reuse stable system instructions.
- Reuse project rules and skill context.
- Preserve stable tool definitions.
- Append new tool results incrementally.
- Avoid rebuilding unchanged prompts.
- Implement precise cache invalidation.
- Preserve correctness when earlier context changes.

Do not claim zero prefill for genuinely new information.

## P5.6 — Background context preparation

- Asynchronous tokenization.
- Background context retrieval.
- Predictive preparation of relevant project information.
- Asynchronous NVMe prefetch.
- Background context compression.
- Prepare available context while external tools execute.
- Overlap independent CPU, GPU, RAM, and storage operations.
- Prioritize foreground inference.
- Avoid excessive background resource usage.

## P5.7 — Native PolyStrata optimization

Audit and improve existing:

- BasinKV.
- Conversation caching.
- NVMe context management.
- Native HIP prefill.
- Batched prefill.
- Chunked prefill.
- MoE expert prefetching.
- Memory transfers.
- Persistent cache checkpoints.
- RAM, VRAM, and NVMe coordination.

Preserve native PolyStrata performance.

Preserve speculative decoding.

Preserve existing Qwen4 and Qwen3.8 support.

Do not duplicate backend optimizations inside Mingbird.

Expose backend-specific capabilities through universal adapters.

## P5.8 — Tool-aware inference

Optimize continuous development involving:

- Thinking.
- Reading files.
- Writing files.
- Editing code.
- Shell commands.
- Structured tool calls.
- Processing tool results.
- Independent review.
- Autonomous continuation.

Resume inference using preserved context and newly processed information instead of unnecessarily rebuilding the entire conversation.

## P5.9 — Resource scheduling

Monitor:

- CPU.
- GPU.
- RAM.
- VRAM.
- NVMe.
- Model residency.
- Background activity.

Prioritize active inference.

Minimize idle resource consumption.

Use bounded concurrency.

Coordinate inference and training workloads.

Avoid unnecessary background polling.

## P5.10 — Efficiency diagnostics

Measure:

- Prefill tokens per second.
- Generation tokens per second.
- Time to first token.
- Cached versus newly processed tokens.
- Cache hit rates.
- Tool-call continuation latency.
- Context restoration latency.
- Compression effectiveness.
- Token usage per task.
- Worker overhead.
- Model-switching overhead.
- Repeated tool calls.
- Stalled execution.
- Actual task completion time.

Compare against verified baselines.

### P5 acceptance gate

Verify continuous inference, cache reuse, long-context recall, tool-call continuation, task correctness, resource consumption, and actual development efficiency.

---

# P6 — Dataset Studio, Unsloth, and model training

## P6.1 — Universal training architecture

Implement native Rust training management with external training adapters.

Support compatible:

- Unsloth.
- PyTorch.
- Hugging Face Transformers.
- PEFT.
- TRL.
- Future training frameworks.

Reuse existing environments.

Support native Windows, WSL, Linux, and container-based environments where compatible.

External training frameworks may use Python.

Do not reintroduce a permanent Python application bridge.

## P6.2 — Hugging Face dataset explorer

- Dataset discovery.
- Dataset search.
- Dataset cards.
- Dataset previews.
- Dataset licensing.
- Repository revisions.
- Authorized gated datasets.
- Authorized private datasets.
- Dataset downloads.
- Interrupted-download recovery.
- Existing-file reuse.

## P6.3 — Dataset library

Support:

- JSON.
- JSONL.
- CSV.
- Parquet.
- Plain text.
- Conversation datasets.
- Instruction datasets.
- Coding datasets.
- Tool-call datasets.
- Preference datasets.
- Compatible multimodal datasets.

Maintain dataset metadata and provenance.

Preserve original datasets.

## P6.4 — Dataset processing

- Dataset preview.
- Dataset editing.
- Schema validation.
- Data cleaning.
- Deduplication.
- Quality filtering.
- Token counting.
- Conversation-template validation.
- Training splits.
- Validation splits.
- Test splits.
- Dataset versioning.
- Dataset merging.
- Incremental processing.
- Large-dataset streaming.
- License tracking.
- Sensitive-data inspection.

## P6.5 — AI-assisted dataset generation

Use authorized local and cloud models to generate:

- Instruction examples.
- Coding examples.
- Reasoning examples.
- Tool-call examples.
- Conversation examples.
- Domain-specific examples.
- Preference pairs.
- Synthetic training data.

Support independent quality review.

Detect duplicates and incorrect answers.

Distinguish generated data from verified source material.

Preserve provenance.

Minimize unnecessary cloud usage.

Never upload private project data without authorization.

## P6.6 — Unsloth integration

Support compatible:

- LoRA.
- QLoRA.
- Supervised fine-tuning.
- Continued pretraining.
- Preference optimization.
- DPO.
- Reinforcement-learning-based training where supported.
- Full-parameter fine-tuning where hardware permits.
- Long-context fine-tuning.
- Dense model training.
- MoE training where compatible.
- Multimodal training where compatible.

Verify actual framework, model, hardware, and operating-system support.

Do not assume all Unsloth features support AMD.

## P6.7 — Training configuration

Support compatible settings for:

- Base model.
- Dataset.
- Training method.
- Learning rate.
- Batch size.
- Gradient accumulation.
- Training steps.
- Epochs.
- Maximum sequence length.
- LoRA rank.
- LoRA alpha.
- LoRA dropout.
- Target modules.
- Optimizer.
- Scheduler.
- Warmup.
- Precision.
- Quantization.
- Gradient checkpointing.
- Evaluation intervals.
- Checkpoint intervals.
- Random seed.

Provide hardware-aware recommendations.

Preserve advanced manual configuration.

## P6.8 — AMD acceleration

Audit compatible:

- ROCm/HIP.
- PyTorch builds.
- Unsloth AMD support.
- Attention kernels.
- Quantization libraries.
- Memory-efficient optimizers.
- Gradient checkpointing.
- CPU offloading.
- RAM management.
- Storage management.
- WSL training.
- Native Linux training.

Preserve GPU drivers.

Preserve existing working training environments.

Verify actual training before claiming compatibility.

## P6.9 — Training job management

- Persistent training jobs.
- Job queues.
- Start.
- Stop.
- Safe pause or checkpoint-and-stop.
- Resume from compatible checkpoints.
- Live logs.
- Training loss.
- Learning-rate tracking.
- Step progress.
- Epoch progress.
- Throughput.
- Estimated completion time.
- CPU monitoring.
- GPU monitoring.
- RAM monitoring.
- VRAM monitoring.
- Disk-space monitoring.
- Out-of-memory diagnostics.
- Failed-job recovery.
- Checkpoint integrity verification.

Support long-running training independently of chat activity.

Do not silently restart training from step zero.

## P6.10 — Training efficiency

- Reuse tokenized datasets.
- Reuse compatible training caches.
- Stream large datasets.
- Preserve checkpoint efficiency.
- Coordinate training and inference resources.
- Prevent conflicting GPU workloads.
- Avoid unnecessary model duplication.
- Preserve existing inference performance.

## P6.11 — Model evaluation

Compare base and trained models using:

- Validation loss.
- Perplexity where appropriate.
- Coding accuracy.
- Reasoning quality.
- Instruction following.
- Tool-call accuracy.
- Context recall.
- Domain-specific benchmarks.
- Real development tasks.
- Generation speed.
- Resource consumption.

Use independent evaluation datasets.

Detect overfitting and quality regressions.

Preserve reproducibility records.

## P6.12 — Export and deployment

Support compatible:

- LoRA adapter export.
- Adapter loading.
- Adapter merging.
- Safetensors export.
- GGUF conversion.
- Quantization.
- Local model registration.
- Deployment to compatible inference backends.
- Base versus trained model comparison.

Preserve original models.

Do not overwrite working model files.

Allow optional Hugging Face publishing only after explicit user approval.

### P6 acceptance gate

Verify actual dataset processing, training smoke tests, checkpoint creation, interruption and resume, evaluation, export, and fine-tuned model inference.

---

# P7 — 3D, game development, and engineering integration

## P7.1 — Universal development workspace

Support:

- Existing local projects.
- Authorized Git repositories.
- Project creation.
- Workspace selection.
- Build configuration.
- Dependency inspection.
- Test execution.
- Debugging.
- Log inspection.
- Artifact management.
- Project-specific rules and skills.

Preserve existing development environments.

## P7.2 — Unity integration

Detect existing Unity installations and Unity Hub.

Support compatible:

- Project discovery.
- Project creation.
- Project inspection.
- C# development.
- Scene inspection.
- Asset management.
- Editor integration.
- Compilation.
- Build execution.
- Test execution.
- Log collection.
- Performance diagnostics.
- AI-assisted development.

Verify actual Unity project behavior.

## P7.3 — Unreal Engine integration

Detect existing Unreal Engine installations.

Support compatible:

- Project discovery.
- C++ development.
- Blueprint inspection and authorized editing through supported interfaces.
- Asset management.
- Editor integration.
- Compilation.
- Build execution.
- Test execution.
- Log inspection.
- Performance diagnostics.
- AI-assisted development.

Verify actual Unreal project behavior.

## P7.4 — Blender integration

Detect existing Blender installations.

Support compatible:

- Project discovery.
- Scene inspection.
- Python scripting.
- Modeling workflows.
- Material workflows.
- Animation workflows.
- Rendering.
- Asset conversion.
- Import and export.
- AI-assisted asset development.

Preserve original assets and project files.

## P7.5 — Game development workflows

Support authorized:

- Game scripting.
- Mod development.
- Asset pipelines.
- Configuration editing.
- Build automation.
- Automated testing.
- Save-safe testing.
- Performance analysis.
- Error diagnosis.
- Dependency compatibility checks.

Use isolated test environments.

Protect game saves, mods, profiles, and working installations.

## P7.6 — Repository and build integration

- Local Git repositories.
- Repository inspection.
- Branch management.
- Local development workflows.
- Build automation.
- Test automation.
- Change inspection.
- Red/green diffs.
- Dependency validation.
- Rollback support.

Never publish private repositories without authorization.

### P7 acceptance gate

Demonstrate actual development workflows with installed Unity, Unreal Engine, and Blender tools, including real builds, tests, or verified editor operations.

---

# P8 — Native Android companion and remote integration

## P8.1 — Android companion preservation

Preserve the existing native Android application.

Maintain:

- Secure pairing.
- Certificates.
- Authentication.
- Authorized remote connectivity.
- Existing user data.
- Existing connection configurations.

Pairing design (owner decision, 2026-12-18):

- Pair once, by scanning a QR code or typing a short one-time code.
- Connect over Tailscale HTTPS, with no certificate to import or address and token to copy.
- The pairing survives desktop restarts.
- The desktop keeps only a hash of the phone's token.
- The desktop can remove a paired phone.

## P8.2 — Unified remote workspace

Support:

- Project navigation.
- Independent chat threads.
- Conversation synchronization.
- Roadmap visibility.
- Worker activity.
- Execution status.
- Model selection.
- Model download status.
- Training-job monitoring.
- Remote steering.
- Remote approvals.
- Remote stop.
- Remote resume.
- Interrupted-turn recovery.

## P8.3 — Remote protocol

- Versioned desktop/mobile protocol.
- Secure authentication.
- Connection health.
- Reconnection.
- Offline-state handling.
- Synchronization recovery.
- Prevent duplicate remote commands.
- Preserve pending actions safely.
- Protect credentials.
- Preserve authorized remote access.

Added requirements (owner decision, 2026-12-18):

- Replies in the open chat arrive on the phone in full, not cut to a short tail.
- A stopped or failed turn never needs an unlock step, from either device (see P10.2).

## P8.4 — Android development tools

Preserve and verify:

- android devices
- android install-test
- android launch-test
- android logs
- android performance
- android battery

Preserve workspace authorization and worker ownership checks.

Use isolated emulator testing.

Do not expose unrestricted ADB.

Do not modify physical-phone data without authorization.

### P8 acceptance gate

Verify actual desktop-to-Android connectivity, project synchronization, remote controls, interrupted-session recovery, and isolated Android development operations.

---

# P9 — Functional acceptance, security, and production engineering

## P9.1 — Complete functional audit

Audit every P0–P8 requirement.

Reconcile all previous Mingbird and MiniMax Studio roadmap requirements.

Verify:

- Native Rust application services.
- Hermes Full Access parity.
- Worker lifecycle.
- Interrupted-turn recovery.
- Autonomous roadmap completion.
- Persistent projects.
- Universal local and cloud inference.
- Hugging Face downloads.
- Model management.
- Agent harness.
- Skills.
- MCP.
- Independent review.
- Continuous inference.
- Incremental prefill.
- Persistent memory.
- Long-context support.
- Dataset management.
- Unsloth training.
- Model evaluation.
- Model export.
- Unity integration.
- Unreal Engine integration.
- Blender integration.
- Android compatibility.

## P9.2 — Security and integrity

- Secure credential storage.
- Credential redaction.
- Private project protection.
- Incoming argument validation.
- Untrusted external-content handling.
- Permission enforcement.
- Workspace authorization.
- Destructive-operation safeguards.
- Dependency integrity.
- Relevant vulnerability auditing.
- Extension isolation.
- Secure remote connectivity.
- Preserve local-first control.

## P9.3 — Testing

Perform:

- Rust unit tests.
- Integration tests.
- Behavioral parity tests.
- Fault-injection tests.
- Actual installed-application tests.
- Real coding tasks.
- Real training tasks.
- Long-running development sessions.
- Concurrent project tests.
- Worker failure tests.
- Long-context inference tests.
- Storage recovery tests.
- Memory-leak tests.
- Resource-leak tests.
- Repeated startup and shutdown tests.
- Android synchronization tests.

Do not confuse compilation or unit-test success with production acceptance.

## P9.4 — Hardware and performance verification

Use the current verified hardware configuration.

Existing hardware reference:

- AMD Ryzen 7 5800X.
- AMD Radeon RX 6700 XT 12GB.
- Existing system RAM.
- Existing NVMe storage.

Verify current hardware before selecting configurations.

Measure:

- Application startup time.
- Idle resource usage.
- UI responsiveness.
- Inference performance.
- Prefill performance.
- Training performance.
- Context restoration.
- Worker overhead.
- Storage activity.
- Resource leaks.
- Actual task completion time.

Compare against existing verified baselines.

## P9.5 — Maintenance and diagnostics

- Application health.
- Backend health.
- Training health.
- Structured logs.
- Configurable diagnostic verbosity.
- Bounded log storage.
- Local diagnostic export.
- Installation integrity verification.
- Versioned configuration migrations.
- Safe application updates.
- Pre-update backups.
- Failed-update recovery.
- Rollback to the last verified release.

### P9 acceptance gate

The application must be functionally stable before the final comprehensive UI redesign.

Do not remove unresolved requirements to advance the roadmap.

---

# P10 — Comprehensive native Slint Hermes-style UI redesign

This is the final major development stage.

Use the actual installed Hermes application as the primary reference for chat and project usability.

Use Slint for the native desktop interface.

Do not merely reproduce the existing React interface in Slint.

## P10.1 — Main navigation

Provide dedicated sections for:

- AI Workspace.
- Development Studio.
- Model Explorer.
- Training Studio.
- Dataset Studio.
- 3D and Game Studio.
- Agent Manager.
- Remote Studio.
- Settings.
- Diagnostics.

Keep the primary conversation interface clean.

## P10.2 — Hermes-style projects and chats

- Expandable projects.
- Independent chat threads.
- Standalone conversations.
- Recent chats.
- New chat controls.
- New project controls.
- Search.
- Rename.
- Archive.
- Resizable panels.
- Responsive layout.
- Restore selected project and thread.

Stopped and failed turns (owner decision, 2026-12-18):

- A chat never locks when the user stops a turn or something goes wrong. The next message just sends.
- The app itself makes sure the stopped run has ended, without asking the user.
- Nothing is replayed automatically.
- A short note says the turn stopped partway and what changed.
- The legacy "check interruption recovery" lock is not carried over.

## P10.3 — Chat experience

- Clean message presentation.
- Clean composer.
- Enter-to-send.
- Multiline composition.
- Attachments.
- Integrated model selector.
- Smooth streaming.
- Automatic scrolling.
- Manual scrolling override.
- Readable Markdown.
- Readable code blocks.
- Clear execution status.
- Clear interruption status.
- Accessible retry and resume.

## P10.4 — Thinking and tool activity

- Expandable provider-returned reasoning.
- Inline tool calls.
- Expandable arguments.
- Expandable tool results.
- Actual execution timing.
- Sequential presentation of thinking, tools, and responses.
- Readable diagnostics.
- Actionable errors.

Never fabricate reasoning or execution activity.

## P10.5 — Worker interface

- Worker activity inside originating conversations.
- Worker model.
- Worker task.
- Worker status.
- Elapsed time.
- Progress.
- Queued assignments.
- Individual pause.
- Stop.
- Resume.
- Retry.
- Steering.
- Inline approvals.
- Clear worker errors.
- Recovery controls.

## P10.6 — File changes

- Expandable file-change sections.
- Added file indicators.
- Modified file indicators.
- Deleted file indicators.
- Red/green diffs.
- Accurate change evidence.
- Incremental refresh.
- Large-workspace handling.
- Preserve changes across interruptions.

Scope (owner decision, 2026-12-17):

- List every file written or edited during a turn, including files outside the chat's workspace and files changed by shell commands.
- Include `.github`, `.gitignore` and `.gitattributes`. Keep secret-looking and other hidden files out.

## P10.7 — Project and roadmap interface

- Persistent task board.
- Project-specific roadmaps.
- Task-to-thread navigation.
- Dependencies.
- Progress.
- Blockers.
- Acceptance evidence.
- Resume and retry.
- Project rules.
- Project memory.
- Project skills.
- Workspace settings.
- Model assignments.
- Worker assignments.

## P10.8 — Full Access interface

- Visible permission mode.
- Accessible Full Access selection.
- Hermes-style execution experience.
- Inline approvals.
- Clear command status.
- Actionable permission errors.
- Accessible diagnostics.
- Clear distinction between permitted and restricted operations.

Preserve all P0 safeguards.

## P10.9 — Model Explorer interface

- Hugging Face model discovery.
- Search and filters.
- Model cards.
- Installed model library.
- Download manager.
- Backend manager.
- Quantization selection.
- Hardware compatibility.
- Model configuration.
- Model comparison.
- Benchmarks.
- Model loading and unloading.
- Resource monitoring.
- Model update availability.
- Per-thread model selection.
- Per-worker model selection.

## P10.10 — Training Studio interface

- Training dashboard.
- Training configuration.
- Job queue.
- Live loss charts.
- Learning-rate charts.
- Resource monitoring.
- Training logs.
- Checkpoint manager.
- Evaluation dashboard.
- Base versus fine-tuned comparison.
- Export.
- Deployment.

## P10.11 — Dataset Studio interface

- Hugging Face dataset explorer.
- Dataset library.
- Dataset preview.
- Dataset editor.
- Dataset generation.
- Cleaning.
- Deduplication.
- Validation.
- Token statistics.
- Dataset splits.
- Version history.
- Provenance.

## P10.12 — 3D and Game Studio interface

- Unity workspace.
- Unreal Engine workspace.
- Blender workspace.
- Project selection.
- Editor connection status.
- Asset management.
- Build controls.
- Test controls.
- Logs.
- Diagnostics.
- AI-assisted development.

## P10.13 — Context and efficiency interface

- Context loading indicators.
- Cache reuse indicators.
- Prefill status.
- Inference status.
- Token usage.
- Context capacity.
- Context compression status.
- Model health.
- Resource diagnostics.

Keep advanced diagnostics accessible without cluttering the main conversation.

## P10.14 — Visual consistency and accessibility

- Consistent typography.
- Consistent spacing.
- Consistent icons.
- Consistent interactions.
- Dark mode.
- Readability.
- Keyboard navigation.
- DPI scaling.
- Resizable panels.
- Responsive layouts.
- Efficient long-conversation rendering.
- Virtualized large lists where beneficial.
- Responsive streaming.
- Efficient background updates.

Do not remove functionality to simplify the interface.

## P10.15 — Android UI alignment

Adapt the unified experience to the existing Android companion.

Preserve:

- Projects.
- Threads.
- Roadmaps.
- Workers.
- Models.
- Training monitoring.
- Approvals.
- Recovery controls.
- Secure synchronization.

### P10 acceptance gate

Compare actual installed Mingbird against Hermes for chat, project organization, Full Access usability, and responsiveness.

Verify all P0–P9 functionality after redesign.

Phone parity and design (owner decision, 2026-12-18):

- The Android companion offers the full functionality of the desktop application.
- It uses a clean chat layout: message list, bottom composer, side list of chats, light and dark.
- Anything that would widen what a lost or stolen phone could do, such as approving requests, changing keys or deleting, needs the owner's explicit approval before it is built.

Second Android app for Mingbird AI Studio (owner decision, 2026-12-18):

- A separate app made for Mingbird AI Studio, installable alongside the current companion.
- Written in Rust with a Slint interface, sharing the pairing protocol code with the desktop application.
- One-time scan pairing, chat layout, visible thinking and tool activity, and no unlock step.
- Not built until the Mingbird desktop application is finished. Until then, phone work happens only on the current companion for the legacy MiniMax application.

---

# P11 — Final native migration and production release

## P11.1 — Native architecture verification

Verify:

- Native Rust application core.
- Native Slint desktop interface.
- No permanent Python application bridge.
- No permanent React/Vite desktop dependency.
- No unnecessary duplicate application runtimes.
- Temporary migration adapters removed after parity.
- External development-language support preserved.
- External inference and training runtimes preserved.

## P11.2 — Final data migration

- Preserve Mingbird projects.
- Preserve MiniMax Studio projects.
- Preserve conversations.
- Preserve roadmaps.
- Preserve settings.
- Preserve model files.
- Preserve datasets.
- Preserve training checkpoints.
- Preserve skills.
- Preserve Android pairing.
- Verify migration integrity.
- Maintain reversible backups.

## P11.3 — OpenCode replacement acceptance

Verify Mingbird can replace required OpenCode workflows.

Test:

- Coding.
- Tool execution.
- Project management.
- Model selection.
- Local and cloud inference.
- Persistent memory.
- Long context.
- Autonomous task completion.
- Worker coordination.
- Recovery.

Do not remove OpenCode until replacement acceptance passes.

## P11.4 — Packaging and installation

- Native application packaging.
- Installer verification.
- Upgrade verification.
- Desktop shortcuts.
- Installation integrity.
- Configuration migration.
- Safe updates.
- Failed-update recovery.
- Rollback verification.

## P11.5 — Final production acceptance

Run complete P0–P11 acceptance.

Verify actual:

- Installed desktop application.
- Android companion.
- Full Access behavior.
- Autonomous development.
- Worker reliability.
- Universal model support.
- Hugging Face integration.
- Continuous inference.
- Dataset management.
- Unsloth training.
- Model deployment.
- Game development integrations.
- Performance.
- Security.
- Maintenance.
- Recovery.

Preserve previous installations until acceptance passes.

Do not retire working applications prematurely.

---

# Mandatory standing development rules

1. Audit existing work before planning replacements.
2. Preserve working projects, code, models, installations, settings, and backups.
3. Continue authorized development without unnecessary pauses.
4. Coordinate concurrent development to prevent conflicting changes.
5. Maintain persistent project state and verified evidence.
6. Never modify Desktop Commander settings or timeouts.
7. Never modify GPU drivers without explicit approval.
8. Never publish private repositories or upload private project files without authorization.
9. Avoid duplicate models, runtimes, and installations.
10. Avoid unauthorized destructive operations.
11. Preserve native Windows execution.
12. Preserve all existing efficiency improvements.
13. Limit concurrent subagents to three.
14. Use subagents only when beneficial.
15. Investigate underlying failures instead of repeatedly retrying.
16. Distinguish implementation, automated testing, live acceptance, and deployment.
17. Report genuine blockers accurately.
18. Preserve previous approved requirements unless explicitly removed.
19. Use isolated testing environments.
20. Preserve rollback paths before risky changes.
21. Provide meaningful development progress updates.
22. Do not confuse an assistant turn ending with project completion.
23. Do not mark incomplete tasks finished.
24. Do not silently substitute components or remove functionality.
25. Use Hermes as the reference for Full Access and chat/project usability.
26. Preserve all approved Mingbird and MiniMax Studio capabilities.
27. Keep new AI installations, models, and training data on C: unless instructed otherwise.
28. Minimize unnecessary token usage, redundant testing, and excessive context loading.
29. Reuse verified evidence and batch independent operations.
30. Never sacrifice accuracy, verification, or safety for speed.
31. Preserve native PolyStrata inference performance.
32. Do not hardcode local AI support to a small list of models.
33. Preserve original datasets, models, and training checkpoints.
34. Verify actual hardware compatibility.
35. Do not remove OpenCode until Mingbird replacement acceptance passes.
36. Do not delete the original Mingbird or MiniMax Studio installations during migration.
37. Keep the unified application core native Rust.
38. Use Slint for the final native desktop interface.
39. Preserve external Python and JavaScript development and training capabilities.
40. Continue until verified completion or a genuine blocker requires user intervention.

# Immediate development instructions

Begin with the merger inventory and architecture audit.

Inspect both existing codebases and active development roadmaps.

Preserve verified work and current worker repairs.

Create an isolated unified development candidate.

Merge existing native Rust migration requirements into this roadmap.

Do not restart completed development unnecessarily.

Implement shared application services once.

Complete dependent phases in order.

Independent backend development, isolated training integration, compatibility audits, and test preparation may proceed concurrently when they do not conflict with active development.

Keep P10 as the dedicated final comprehensive UI redesign.

Maintain persistent evidence throughout development.

Continue until the unified Mingbird AI Studio passes final production acceptance.