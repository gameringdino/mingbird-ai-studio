#!/usr/bin/env python3
"""P0.1 merger audit tool — reproducible static measurements for issue #13.

Every path is an argument. Nothing about the local machine is hardcoded, so
this script can run against any checkout, and its output contains no private
paths unless the caller passes them in.

Subcommands
-----------
bridge    the live MiniMax bridge: local import set, dispatched operations and
          the import set that is not staged as a reference copy
drift     staged reference copies compared against the live source they came
          from, by SHA-256
secrets   credential and private-data pattern scan over the repository and the
          staged reference copies (masked output only)
licenses  release license inventory for the committed Cargo.lock

All subcommands read only. They never import, execute or modify legacy code.
"""
from __future__ import annotations

import argparse
import ast
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

OP_VARIABLES = {"op", "operation", "cmd", "command", "action"}
TEXT_SUFFIXES = {
    ".py", ".rs", ".toml", ".lock", ".md", ".slint", ".json", ".txt", ".yml",
    ".yaml", ".sh", ".ps1", ".cmd", ".js", ".mjs", ".ts", ".tsx", ".css", ".html",
}
COPYLEFT_HINTS = ("gpl", "agpl", "lgpl", "mpl", "epl", "cddl", "osl", "cc-by", "sspl")

SECRET_RULES: list[tuple[str, re.Pattern[str]]] = [
    ("private-key-block", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
    ("aws-access-key", re.compile(r"\bAKIA[0-9A-Z]{16}\b")),
    ("github-token", re.compile(r"\bgh[pousr]_[A-Za-z0-9]{30,}\b")),
    ("slack-token", re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}\b")),
    ("jwt", re.compile(r"\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{5,}")),
    ("bearer-header", re.compile(r"[Bb]earer\s+[A-Za-z0-9._~+/-]{16,}")),
    (
        "assigned-secret",
        re.compile(
            r"(?i)\b(api[_-]?key|apikey|secret[_-]?key|secret|token|password|passwd|pwd"
            r"|credential|private[_-]?key|access[_-]?key|client[_-]?secret)\b"
            r"\s*[:=]\s*['\"]([^'\"\s]{6,})['\"]"
        ),
    ),
    ("connection-string", re.compile(r"(?i)\b[a-z0-9+.-]+://[^\s:@/]+:[^\s@/]+@[^\s/]+")),
    ("user-profile-path", re.compile(r"(?i)[A-Z]:\\\\?Users\\\\?[^\\\\/\s\"']+")),
    ("mail-address", re.compile(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b")),
    ("private-state-path", re.compile(r"(?i)\.minimax[\\/]v2[\\/]sqlite|runtime-state\.sqlite")),
]
PLACEHOLDER = re.compile(
    r"(?i)^(x{3,}|\*+|\.\.\.|changeme|placeholder|example|your[-_a-z0-9]*|none|null|"
    r"todo|fixme|dummy|sample|test|fake|redacted|<[^>]*>|\$\{[^}]*\})$"
)
# Build, cache and version-control output is not source. It is regenerated
# from the tree, it is never committed, and it carries absolute paths from the
# machine that produced it, so scanning it produces false positives.
SKIP_DIRS = {
    ".git", ".hg", ".svn", "target", "build", "node_modules", "__pycache__",
    ".venv", "venv", "dist", "out", ".pytest_cache", ".mypy_cache",
    ".ruff_cache", ".tox", ".gradle", ".idea", ".vscode",
}


# --------------------------------------------------------------------------
# helpers
# --------------------------------------------------------------------------
def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest().upper()


def mask(value: str) -> str:
    value = value.strip().strip("'\"")
    if len(value) <= 4:
        return "*" * len(value)
    return f"{value[:2]}{'*' * (len(value) - 4)}{value[-2:]}"


def write_json(path: Path, payload: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, indent=2), encoding="utf-8")


def summarize_module(path: Path) -> dict:
    """AST-only summary: docstring, public symbols, local imports."""
    source = path.read_text(encoding="utf-8", errors="replace")
    try:
        tree = ast.parse(source)
    except SyntaxError as exc:
        return {"parse_error": str(exc)[:200], "lines": len(source.splitlines())}
    doc = (ast.get_docstring(tree) or "").strip()
    symbols = [
        node.name
        for node in tree.body
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef))
        and not node.name.startswith("_")
    ]
    local: set[str] = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                local.add(alias.name.split(".")[0])
        elif isinstance(node, ast.ImportFrom) and node.level == 0 and node.module:
            local.add(node.module.split(".")[0])
    return {
        "lines": len(source.splitlines()),
        "doc": doc.splitlines()[0] if doc else "",
        "public_symbols": symbols,
        "local_imports": sorted(local),
    }


def resolve_module(name: str, roots: list[Path]) -> Path | None:
    for root in roots:
        candidate = root / f"{name}.py"
        if candidate.is_file():
            return candidate
        package = root / name / "__init__.py"
        if package.is_file():
            return package
    return None


def operation_names(tree: ast.AST) -> list[str]:
    """Operation names from `op == "x"` and `op in ("x", "y")` tests."""
    names: list[str] = []
    for node in ast.walk(tree):
        if not isinstance(node, ast.Compare):
            continue
        left = node.left
        if not (isinstance(left, ast.Name) and left.id in OP_VARIABLES):
            continue
        for comparator in node.comparators:
            if isinstance(comparator, ast.Constant) and isinstance(comparator.value, str):
                names.append(comparator.value)
            elif isinstance(comparator, (ast.Tuple, ast.List, ast.Set)):
                for element in comparator.elts:
                    if isinstance(element, ast.Constant) and isinstance(element.value, str):
                        names.append(element.value)
    unique: list[str] = []
    for name in names:
        if name not in unique:
            unique.append(name)
    return unique


# --------------------------------------------------------------------------
# bridge
# --------------------------------------------------------------------------
def cmd_bridge(args: argparse.Namespace) -> None:
    bridge_path = Path(args.bridge).resolve()
    roots = [Path(root).resolve() for root in (args.minimax_root, args.cli_root) if root]
    tree = ast.parse(bridge_path.read_text(encoding="utf-8", errors="replace"))

    summary = summarize_module(bridge_path)
    candidates = sorted(
        name
        for name in summary["local_imports"]
        if name not in sys.stdlib_module_names and not name.startswith("_")
    )

    modules = []
    for name in candidates:
        resolved = resolve_module(name, roots)
        entry: dict = {"module": name, "resolved": str(resolved) if resolved else None}
        if resolved is None:
            entry["present"] = False
            modules.append(entry)
            continue
        entry["present"] = True
        entry["sha256"] = sha256(resolved)
        entry["bytes"] = resolved.stat().st_size
        entry.update(summarize_module(resolved))
        modules.append(entry)

    operations = operation_names(tree)
    write_json(
        Path(args.out) / "bridge_imports.json",
        {
            "bridge": {
                "path": str(bridge_path),
                "sha256": sha256(bridge_path),
                "bytes": bridge_path.stat().st_size,
                "lines": summary["lines"],
                "doc": summary["doc"],
            },
            "operation_count": len(operations),
            "operations": sorted(operations),
            "modules": modules,
        },
    )
    print(f"operations: {len(operations)}")
    print(f"local imports: {len(modules)}")
    print(f"missing on disk: {sum(1 for m in modules if not m['present'])}")


# --------------------------------------------------------------------------
# drift
# --------------------------------------------------------------------------
def cmd_drift(args: argparse.Namespace) -> None:
    manifest = json.loads(Path(args.manifest).read_text(encoding="utf-8-sig"))
    reference_root = Path(args.reference_root).resolve()
    live_roots = {
        "minimax": Path(args.minimax_root).resolve() if args.minimax_root else None,
        "mingbird": Path(args.mingbird_root).resolve() if args.mingbird_root else None,
    }

    by_sha: dict[str, Path] = {}
    if reference_root.is_dir():
        for path in reference_root.rglob("*"):
            if path.is_file() and path.suffix.lower() in TEXT_SUFFIXES:
                by_sha.setdefault(sha256(path), path)

    rows = []
    for record in manifest:
        family = str(record.get("family", "")).lower()
        key = next((k for k in live_roots if k in family and live_roots[k]), None)
        if key is None:
            continue
        name = Path(record["relative_path"]).name
        live = live_roots[key] / name
        row = {
            "family": key,
            "relative_path": record["relative_path"],
            "staged_sha256": record["sha256"],
            "staged_bytes": record["bytes"],
        }
        staged_copy = by_sha.get(record["sha256"])
        row["staged_copy_found"] = staged_copy is not None
        if live.is_file():
            row["live_sha256"] = sha256(live)
            row["matches_staged"] = row["live_sha256"] == record["sha256"]
        else:
            row["live_present"] = False
        rows.append(row)

    summary = {}
    for key in live_roots:
        family_rows = [r for r in rows if r["family"] == key]
        if not family_rows:
            continue
        summary[key] = {
            "staged": len(family_rows),
            "live_present": sum(1 for r in family_rows if r.get("live_sha256")),
            "matches_staged": sum(1 for r in family_rows if r.get("matches_staged")),
        }

    write_json(Path(args.out) / "drift.json", {"summary": summary, "rows": rows})
    print(json.dumps(summary, indent=2))


# --------------------------------------------------------------------------
# secrets
# --------------------------------------------------------------------------
def is_placeholder(value: str) -> bool:
    """A documented stand-in, not a real secret or a real account name.

    Covers the whole-token forms and anything written with an angle-bracket
    placeholder, such as a documented example profile path."""
    text = str(value).strip().strip("'\"")
    if "<" in text and ">" in text:
        return True
    return bool(PLACEHOLDER.match(text))


def scan_text(text: str, label: str, name: str) -> list[dict]:
    hits: list[dict] = []
    for lineno, line in enumerate(text.splitlines(), start=1):
        if len(line) > 4000:
            continue
        for rule_id, pattern in SECRET_RULES:
            for match in pattern.finditer(line):
                raw = match.group(0)
                secret = match.group(match.lastindex or 0) if match.lastindex else raw
                hits.append(
                    {
                        "target": label,
                        "file": name,
                        "line": lineno,
                        "rule": rule_id,
                        "preview": mask(raw),
                        "length": len(raw),
                        "placeholder": is_placeholder(secret),
                    }
                )
    return hits


def cmd_secrets(args: argparse.Namespace) -> None:
    roots = [(Path(args.repo_root).resolve(), "repo")]
    if args.reference_root:
        roots.append((Path(args.reference_root).resolve(), "reference"))

    hits: list[dict] = []
    scanned = 0
    for root, label in roots:
        if not root.is_dir():
            continue
        for path in root.rglob("*"):
            if not path.is_file() or path.suffix.lower() not in TEXT_SUFFIXES:
                continue
            if any(part in SKIP_DIRS for part in path.relative_to(root).parts[:-1]):
                continue
            scanned += 1
            hits.extend(
                scan_text(
                    path.read_text(encoding="utf-8", errors="replace"), label, path.name
                )
            )

    real = [h for h in hits if not h["placeholder"]]
    write_json(
        Path(args.out) / "secret_scan.json",
        {
            "files_scanned": scanned,
            "real_hit_count": len(real),
            "placeholder_hit_count": len(hits) - len(real),
            "real_hits": real,
        },
    )
    print(f"files scanned: {scanned}")
    print(f"real hits: {len(real)}")
    for hit in real:
        print(
            f"  [{hit['rule']}] {hit['target']}/{hit['file']}:{hit['line']} "
            f"preview={hit['preview']}"
        )


# --------------------------------------------------------------------------
# licenses
# --------------------------------------------------------------------------
def cmd_licenses(args: argparse.Namespace) -> None:
    manifest_path = Path(args.manifest_path).resolve()
    with tempfile.TemporaryDirectory() as tmp:
        metadata_path = Path(tmp) / "metadata.json"
        result = subprocess.run(
            [
                "cargo",
                "metadata",
                "--format-version",
                "1",
                "--manifest-path",
                str(manifest_path),
            ],
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        if result.returncode != 0:
            sys.stderr.write((result.stderr or "")[-2000:])
            sys.stderr.write(
                "\ncargo metadata failed; retry with network access or a warm "
                "registry cache.\n"
            )
            raise SystemExit(result.returncode)
        metadata_path.write_text(result.stdout, encoding="utf-8")
        data = json.loads(metadata_path.read_text(encoding="utf-8"))
    workspace_ids = set(data.get("workspace_members", []))
    rows = []
    for package in data.get("packages", []):
        rows.append(
            {
                "name": package.get("name"),
                "version": package.get("version"),
                "license": package.get("license"),
                "license_file": package.get("license_file"),
                "kind": "workspace"
                if package.get("id") in workspace_ids
                else "registry",
            }
        )

    registry = [r for r in rows if r["kind"] == "registry"]
    with_expr = [r for r in registry if r["license"]]
    with_file = [r for r in registry if not r["license"] and r["license_file"]]
    with_neither = [r for r in registry if not r["license"] and not r["license_file"]]
    copyleft = sorted(
        {
            f"{r['name']} {r['version']} ({r['license']})"
            for r in with_expr
            if any(hint in r["license"].lower() for hint in COPYLEFT_HINTS)
        }
    )

    summary = {
        "total_packages": len(rows),
        "workspace_members": len(rows) - len(registry),
        "registry_packages": len(registry),
        "with_license_expression": len(with_expr),
        "with_license_file_only": len(with_file),
        "with_neither": len(with_neither),
        "copyleft_or_weak_copyleft": copyleft,
    }
    write_json(
        Path(args.out) / "license_inventory.json",
        {"summary": summary, "packages": rows},
    )
    print(json.dumps(summary, indent=2))


# --------------------------------------------------------------------------
def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)

    bridge = subparsers.add_parser("bridge", help="live bridge imports and operations")
    bridge.add_argument("--bridge", required=True, help="path to bridge.py")
    bridge.add_argument("--minimax-root")
    bridge.add_argument("--cli-root")
    bridge.add_argument("--out", default=".")
    bridge.set_defaults(func=cmd_bridge)

    drift = subparsers.add_parser("drift", help="staged copies versus live source")
    drift.add_argument("--manifest", required=True, help="source-audit.json")
    drift.add_argument("--reference-root", required=True)
    drift.add_argument("--minimax-root")
    drift.add_argument("--mingbird-root")
    drift.add_argument("--out", default=".")
    drift.set_defaults(func=cmd_drift)

    secrets = subparsers.add_parser("secrets", help="credential pattern scan")
    secrets.add_argument("--repo-root", required=True)
    secrets.add_argument("--reference-root")
    secrets.add_argument("--out", default=".")
    secrets.set_defaults(func=cmd_secrets)

    licenses = subparsers.add_parser("licenses", help="release license inventory")
    licenses.add_argument("--manifest-path", required=True, help="path to Cargo.toml")
    licenses.add_argument("--out", default=".")
    licenses.set_defaults(func=cmd_licenses)

    args = parser.parse_args()
    Path(args.out).mkdir(parents=True, exist_ok=True)
    args.func(args)


if __name__ == "__main__":
    main()
