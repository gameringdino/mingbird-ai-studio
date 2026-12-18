# CI parity baseline

Issue: #13 (P0.1 — Merger inventory). Roadmap: [P0.1](ROADMAP.md#p01--merger-inventory).

Status: the native baseline is reproducible. The three CI commands, their exit
codes and their test counts are recorded here, the hosted runs that verify the
same tree are named, and the limits of what the baseline proves are stated
rather than glossed.

## 1. What the baseline is

A **baseline** is a known-good state that later work is compared against. It
has to answer two questions exactly:

1. *What command do I run?* — the same command, every time, with the same
   flags.
2. *What did it produce when it was true?* — exit codes and counts, not a
   description of the code.

Without recorded counts, "the tests pass" is an impression, and a test that
disappears looks the same as a test that was never there.

## 2. The baseline commit

| | |
|---|---|
| Baseline commit | `77ee7d04307b8532b455f00e011f3de6dbfb9e6e9abf5d843e57add4aff44fd4` (`fix(studio-core): correct the comment about the OS lock`) |
| Branch | `feature/p0-merger` at `origin`; this branch, `feature/p0.1-inventory`, is based on exactly this commit |
| Rust tree | **changed since the baseline in one respect only**: commit `24797ce` added `license = "MIT OR Apache-2.0"` to `studio-core`, `studio-cli` and `studio-ui`. No Rust source file, no test and no dependency changed. |

The hosted runs verified the tree at `77ee7d0`, **not** this branch's tree.
The difference is those three added `license` lines in the crate manifests:
they change no code, no dependency and no test. The local baseline in
section 4 was measured on this branch's tree, and the hosted run that covers
this branch's tree does not exist yet, because the branch has not been
pushed.

## 3. The three commands

Run from the `rust` directory of the repository:

```bash
cargo fmt --all -- --check
cargo clippy --offline --locked --workspace --all-targets -- -D warnings
cargo test --offline --locked --workspace
```

`--locked` is not optional: it fails if `Cargo.lock` would change, so a
dependency can never drift underneath a recorded result.

## 4. The recorded baseline

Measured locally on Windows 11 with `cargo 1.100.0 (3acc79c0c 2026-11-05)`,
Rust dependencies already cached, no downloads, no provider or paid sessions:

| Command | Exit code | Result |
|---|---|---|
| `cargo fmt --all -- --check` | **0** | no formatting differences |
| `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` | **0** | clean, including the `studio-ui` and `slint` targets; finished in 54.41 s |
| `cargo test --offline --locked --workspace` | **0** | see below |

Test counts, per binary:

| Test binary | Tests | Result |
|---|---|---|
| `studio-core` integration tests (`tests/core.rs`) | 24 | 24 passed, 0 failed, 12.81 s |
| `studio-core` lock-race tests (`tests/lock_races.rs`) | 4 | 4 passed, 0 failed, 0.14 s |
| `studio-core` unit tests (`src/lib.rs`) | 0 | ok |
| `studio-cli` unit tests (`src/main.rs`) | 0 | ok — **the CLI crate has no automated tests** |
| `studio-ui` unit tests (`src/main.rs`) | 0 | ok — **the UI crate has no automated tests** |
| doc-tests | 0 | ok |
| **Total** | **28** | **28 passed, 0 failed** |

**Reading the test output.** The `ERROR: The process with PID … could not be
terminated` lines that appear during the run are the Windows `taskkill`
output from the process-tree teardown of workers that have already exited.
They are noise from the harness, not failures: the test binary reports
`test result: ok` and the command exits 0.

## 5. The hosted runs that verify the same tree

The workflow is `.github/workflows/rust-ci.yml` (Native Rust CI) plus
`repository-checks.yml` (Repository foundation checks). Both run on
`windows-latest`. The Rust workflow sets `GIT_DEFAULT_HASH=sha256`, detaches
at `GITHUB_SHA`, and then **verifies** that the checked-out commit equals the
event SHA before it does anything else, so a run cannot silently test a
different tree than the one it claims to.

| Run | Workflow | Commit | Conclusion |
|---|---|---|---|
| `50204899771` | Native Rust CI | `77ee7d0` | **success** (6m17s, 2026-12-18T01:53:34Z) |
| `50204899703` | Repository foundation checks | `77ee7d0` | **success** (21s) |
| `50173735933` | Native Rust CI | `4482dd1` | success (6m37s) |
| `49950532176` | Native Rust CI | `27e27df` | success |
| `49950532013` | Repository foundation checks | `27e27df` | success |
| `50172130118` | Native Rust CI | `89234da` | **failure — the Test step** |

The failure is recorded here rather than left out. It was the pause-timeout
test being sensitive to PowerShell start-up time on a loaded runner; commit
`4482dd1` made the pause timeout tests independent of that start-up time, and
the run after it passed. The lesson for the baseline is that a timing
sensitive test is a flaky test, and flaky tests are fixed rather than retried.

## 6. What this baseline does and does not prove

**It proves:** the native Rust workspace compiles; formatting and strict
clippy are clean; 28 automated tests pass; the same tree passes the same
checks on a hosted Windows runner; the dependency graph is pinned by
`Cargo.lock`.

**It does not prove:**

- no live UI acceptance — the Slint UI has no automated test and no recorded
  live acceptance run;
- no Hermes Full Access side-by-side parity — the permission engine is not
  covered by the native tests yet, and the actual Hermes behavioural
  reference is still an open input;
- no provider or network fault injection, and no live provider session;
- the CLI crate's behaviour — it has zero automated tests. Its streaming and
  exit-code behaviour were verified manually earlier and are recorded in
  `docs/TEST_EVIDENCE.md`, but they are not enforced by CI;
- Unix behaviour — pause and stop are Windows-only, and the lock is a
  single-host local-store lock;
- a live application deployment. Nothing is deployed from this baseline.

## 7. How a new module joins the baseline

Under ADR-009 a legacy module is retired only after its native replacement
passes its parity fixture. The baseline is how that is enforced:

1. The fixture is written as a Rust test in the native workspace, against the
   native implementation, not against the legacy module.
2. The fixture runs in `cargo test --offline --locked --workspace`, so it is
   part of the baseline from the moment it lands.
3. The recorded counts in section 4 are updated in the same change, with the
   new test count and the reason for the new fixture.
4. Only then is the legacy module marked retired in
   `docs/MERGER_INVENTORY.md`.

The baseline count going **up** is progress. It going **down** is a deletion
of coverage and has to be argued for explicitly.

## 8. Keeping the baseline honest

- The three commands are the only ones that count. A different flag set is a
  different baseline.
- A result is recorded with its environment: the toolchain version, the
  platform, and whether the registry cache was warm.
- "Compilation alone is not acceptance" and "a green unit test is not a live
  receipt" both hold here. The baseline is the automated floor, not the
  acceptance ceiling.
- Live and deployed results are recorded separately, in
  `docs/TEST_EVIDENCE.md`, and never folded into the automated counts.
