# Release license and secret audit

Issue: #13 (P0.1 — Merger inventory). Roadmap: [P0.1](ROADMAP.md#p01--merger-inventory).

Status: the dependency license inventory for the committed lockfile is complete
and every package declares a license. The secret scan over the repository and
the staged legacy reference copies is clean. Two release-compliance decisions
are still open and are listed in section 5; neither is a technical blocker.

## 1. Scope

| Target | What was audited |
|---|---|
| `rust/Cargo.lock` (committed) | every package in the release dependency graph, with its declared license |
| Repository working tree | 151 files — the native Rust/Slint sources, the repository docs and the audit tool |
| Staged legacy reference copies | all 113 staged Python reference modules (72 Mingbird, 41 MiniMax) |

Method: `cargo metadata` for the dependency graph (the same method the earlier
audit used, so the two results are comparable), and a regex pattern scan for
credential and private-data material. The scan reports a rule id, a file, a
line and a **masked** preview only; no matched value is ever printed in full.

## 2. License inventory

Source of truth: `rust/Cargo.lock`, SHA-256
`A6111672C7E1682B924EE72ABF617862C48FC126B46CBB91682D6609FE37E544`.

| Measure | Value |
|---|---|
| Packages in the lockfile | **556** |
| Workspace members | 3 — `studio-core` 0.1.0, `studio-cli` 0.1.0, `studio-ui` 0.1.0 |
| Registry dependencies | **553** |
| With a license expression | **553** (100%) |
| With only a license file | 0 |
| With neither | **0** |
| Distinct license expressions | 29 |

**Every registry dependency declares a license.** There is no unlabelled
package, so there is no dependency whose terms are unknown.

The earlier stored inventory (`dependency-license-inventory.json`, 325 entries,
322 external dependencies) is **stale**. The committed lockfile now resolves
**553** registry dependencies — 231 more — because PR #110 added the Slint UI
stack and its transitive graph. That file should be regenerated from the
committed lockfile rather than edited; `tools/p01_audit.py licenses` does it.

### 2.1 The license expressions in use

| Expression | Packages |
|---|---|
| `MIT OR Apache-2.0` | 247 |
| `MIT` | 125 |
| `Apache-2.0 OR MIT` | 53 |
| `Unicode-3.0` | 27 |
| `Apache-2.0` | 16 |
| `MIT/Apache-2.0` | 13 |
| `Zlib OR Apache-2.0 OR MIT` | 12 |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 6 |
| `BSD-3-Clause` | 5 |
| and 20 further expressions covering 1–3 packages each | 49 |

Everything except the two clusters below is permissive (MIT, Apache-2.0, BSD,
ISC, Zlib, BSL-1.0, 0BSD, CC0-1.0, Unlicense, Unicode-3.0).

### 2.2 Copyleft and weak-copyleft clusters

**Slint 1.19.1 — 14 crates**, all declaring
`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`:

`slint`, `slint-build`, `slint-macros`, `i-slint-common`, `i-slint-compiler`,
`i-slint-core`, `i-slint-core-macros`, `i-slint-backend-selector`,
`i-slint-backend-testing`, `i-slint-backend-winit`, `i-slint-backend-linuxkms`,
`i-slint-renderer-femtovg`, `i-slint-renderer-skia`, `i-slint-renderer-software`.

The three alternatives are genuine alternatives; the crate ships all three
license texts:

| Option | What it is |
|---|---|
| `GPL-3.0-only` | the standard copyleft license; the toolchain itself is then GPL-3.0 |
| `LicenseRef-Slint-Royalty-free-2.0` | "Slint Royalty-free Desktop, Mobile, and Web Applications License" — intended for people who build desktop, mobile or web applications and do not want copyleft components |
| `LicenseRef-Slint-Software-3.0` | "Slint Software License" — the commercial option |

**`r-efi` 7.2.0** — `MIT OR Apache-2.0 OR LGPL-2.1-or-later`. The LGPL term is
an *alternative*, not a requirement, so this dependency stays permissive while
MIT or Apache-2.0 is chosen. No action is needed; it is listed so that the
"weak copyleft" count in the inventory is not mistaken for an obligation.

### 2.3 The repository's own license

`LICENSE` in the repository root is the full text of the **GNU General Public
License, version 3** (35,823 bytes).

Two consequences:

1. Choosing Slint's `GPL-3.0-only` option is consistent with the license the
   repository already ships. The other two options are still compatible with a
   GPL-3.0 project, but they are a separate, non-copyleft grant from a third
   party and should be read before it is assumed to be free of conditions.
2. The three workspace crates (`studio-core`, `studio-cli`, `studio-ui`) do
   **not** declare a `license` field in their own `Cargo.toml`, even though
   the repository ships the GPL-3.0 text. That is a real gap: the manifest
   and the license file disagree, and `cargo publish` would refuse the crates
   without an explicit `license` field. The fix is one line per crate and is
   tracked in section 5.

### 2.4 The legacy reference copies carry no license metadata

Of the 113 staged Python reference modules, **112 contain no license header,
SPDX identifier or copyright statement at all**; exactly one file mentions
copyright in passing.

This is expected for an internal, owner-written codebase, and it does not
block anything today, because the reference copies are **not** part of the
shipped product — they are behavioral specifications for a Rust
reimplementation (ADR-009: legacy code is never imported as-is). It does mean
one hard rule for the merger: **no legacy Python module may ever be vendored,
copied or imported into the shipped tree.** If one ever is, its redistribution
terms are unknown and must be resolved first. The disposition table in
`docs/MERGER_INVENTORY.md` and `docs/MINIMAX_BRIDGE_IMPORTS.md` is what keeps
that rule enforceable.

## 3. Secret and private-data scan

Eleven rules cover credential material and private data:

| Rule | Looks for |
|---|---|
| `private-key-block` | `-----BEGIN ... PRIVATE KEY-----` |
| `aws-access-key` | `AKIA` + 16 upper-case alphanumerics |
| `github-token` | `ghp_`/`gho_`/`ghu_`/`ghs_`/`ghr_` + 30+ characters |
| `slack-token` | `xoxa-`/`xoxb-`/`xoxp-`/`xoxr-`/`xoxs-` tokens |
| `jwt` | three-part `eyJ...` JSON Web Tokens |
| `bearer-header` | `Bearer` plus a 16+ character credential |
| `assigned-secret` | `api_key`, `secret`, `token`, `password`, `credential`, `client_secret`, … assigned a 6+ character literal |
| `connection-string` | a URL carrying an inline password |
| `user-profile-path` | a Windows user-profile path naming a real account |
| `mail-address` | e-mail addresses |
| `private-state-path` | the native runtime-state database path |

Result over 151 files:

| Measure | Value |
|---|---|
| Files scanned | 151 |
| Matches requiring action | **0** |
| Matches classified as placeholders | **0** |
| Rules verified to fire on synthetic samples | **11 / 11** |

The scanner is self-tested on every run against a synthetic line per rule, so
a zero result means "the rules ran and found nothing" rather than "the rules
did not run". That distinction matters: an earlier scan that reported nothing
because of a broken pattern would look identical on the page.

**Deliberately not in the repository**, per ADR-007 and the standing rules:

- no runtime state, database, model weights, datasets or logs;
- no credentials, tokens or keys of any kind;
- no account names or user-profile paths;
- no local evidence screenshots or raw captures;
- no reference Python code — only the native Rust/Slint baseline is committed.

## 4. What is not covered

- This is a **metadata** audit, not a legal opinion. It reports the license
  each dependency declares. It does not judge whether a particular
  distribution, pricing model or deployment satisfies those terms, and it is
  not a substitute for a legal review before a public release.
- It does not audit transitive dependencies that a future dependency might
  pull in; the inventory must be regenerated whenever the lockfile changes.
- It does not audit the two legacy applications' own outbound network calls,
  telemetry or account bindings. Those are a runtime-behaviour question, not a
  licensing one, and stay with the phase that owns them.
- Vulnerability scanning (CVEs, advisories) is **not** covered here. The
  lockfile's `checksum` field pins every crate's content, which proves
  provenance but says nothing about known vulnerabilities.

## 5. Open release-compliance items

| # | Item | Why it matters | Who decides |
|---|---|---|---|
| 1 | Choose the Slint license option: `GPL-3.0-only`, `LicenseRef-Slint-Royalty-free-2.0` or `LicenseRef-Slint-Software-3.0` | It is the only copyleft cluster in the dependency graph, and the choice determines the terms of the distributed binary | The user, with a legal read of the two non-GPL texts |
| 2 | Add an explicit `license` field to `studio-core`, `studio-cli` and `studio-ui` | The manifests disagree with the GPL-3.0 `LICENSE` file, and `cargo publish` would refuse the crates | The implementing agent, with the user's choice from item 1 |
| 3 | Regenerate the stored dependency license inventory from the committed lockfile | The stored file describes the pre-UI lockfile (325 packages against 553) | The implementing agent |
| 4 | Keep the rule that no legacy Python module is ever vendored into the shipped tree | 112 of 113 reference copies have no license metadata at all | Standing rule, enforced by the disposition tables |

Item 1 is a user decision and is deliberately **not** made here. Items 2 and 3
are mechanical and belong to the phase that prepares the release; they are
recorded here so they are not lost.

## 6. Reproduction

```bash
python tools/p01_audit.py licenses \
  --manifest-path <checkout>/rust/Cargo.toml --out <output-dir>

python tools/p01_audit.py secrets \
  --repo-root <checkout> --reference-root <staging-root>/reference --out <output-dir>
```

The license subcommand runs `cargo metadata`, which needs either a warm
registry cache or one network fetch of the crates that are not cached yet.
The secret subcommand needs nothing beyond Python 3.11 or newer.
