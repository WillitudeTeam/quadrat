#!/usr/bin/env python3
"""Enforce domain neutrality across quadrat crates and dependencies.

Checks:
1. Dependency graph (`cargo metadata --format-version 1`): zero workspace or
   transitive packages matching domain crate prefixes (`willitude*`, `desk*`,
   `willy*`, `rustledger*`).
2. Public Rust API & CSS vocabulary across `crates/*/src/**/*.rs` (excluding
   `#[cfg(test)]` modules and `examples/`): bans quant/Desk and accounting/Willy
   domain stems in public identifiers, CSS classes, CSS custom properties, and
   `data-*` attributes.
"""

from __future__ import annotations

import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

FORBIDDEN_CRATE_RE = re.compile(r"^(willitude|desk|willy|rustledger)([-_].*)?$")

BANNED_SINGLE_WORDS = {
    "desk",
    "willitude",
    "holdout",
    "strategy",
    "backtest",
    "owner",
    "tca",
    "pnl",
    "drawdown",
    "sharpe",
    "willy",
    "beancount",
    "jeonse",
    "rent",
    "depreciation",
}

BANNED_COMPOUND_STEMS = {
    "book_id",
    "capital_ramp",
    "real_estate",
    "building_register",
    "lease_deposit",
    "journal_entry",
}

# Zero exceptions: all public Rust API items and CSS hooks in `crates/` must stay neutral.
LEGACY_ALLOWLIST: set[str] = set()

PUB_ITEM_RE = re.compile(
    r"^\s*pub\s+(?:(?:async|const|unsafe)\s+)*"
    r"(?:fn|struct|enum|trait|type|const|static|mod)\s+([A-Za-z_][A-Za-z0-9_]*)\b"
)
PUB_FIELD_RE = re.compile(r"^\s*pub\s+([a-z_][a-z0-9_]*)\s*:")
CSS_CLASS_RE = re.compile(r"\.(w-[a-z0-9-]+)")
HTML_CLASS_RE = re.compile(r'class\s*:\s*"([^"]+)"')
CSS_VAR_RE = re.compile(r"--(w-[a-z0-9-]+)")
DATA_ATTR_RE = re.compile(r"\b(data-[a-z0-9-]+)\b")
CAMEL_SPLIT_RE = re.compile(r"[A-Z]?[a-z0-9]+|[A-Z]+(?=[A-Z][a-z]|\b)")


def tokenize_identifier(ident: str) -> list[str]:
    tokens: list[str] = []
    for part in re.split(r"[^A-Za-z0-9]+", ident):
        if not part:
            continue
        for sub in CAMEL_SPLIT_RE.findall(part):
            tokens.append(sub.lower())
    return tokens


def find_banned_term(ident: str) -> str | None:
    tokens = tokenize_identifier(ident)
    for tok in tokens:
        if tok in BANNED_SINGLE_WORDS:
            return tok
    snake = "_".join(tokens)
    for stem in BANNED_COMPOUND_STEMS:
        if f"_{stem}_" in f"_{snake}_":
            return stem
    return None


def strip_test_modules(source: str) -> str:
    """Drop `#[cfg(test)]` or `#[cfg(all(test, ...))]` module blocks at file tail."""
    lines = source.splitlines()
    out: list[str] = []
    skip_depth = 0
    pending_test_cfg = False
    for line in lines:
        stripped = line.strip()
        if skip_depth > 0:
            skip_depth += line.count("{") - line.count("}")
            continue
        if stripped.startswith("#[cfg(") and "test" in stripped:
            pending_test_cfg = True
            continue
        if pending_test_cfg:
            if stripped.startswith("mod ") and "{" in stripped:
                skip_depth = line.count("{") - line.count("}")
                pending_test_cfg = False
                continue
            if stripped and not stripped.startswith("#["):
                pending_test_cfg = False
        out.append(line)
    return "\n".join(out)


def check_dependency_graph() -> list[str]:
    proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--all-features"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    meta = json.loads(proc.stdout)
    errors: list[str] = []
    for pkg in meta.get("packages", []):
        name = pkg.get("name", "")
        if FORBIDDEN_CRATE_RE.match(name):
            errors.append(f"forbidden package in cargo metadata graph: {name}")
        for dep in pkg.get("dependencies", []):
            dep_name = dep.get("name", "")
            if FORBIDDEN_CRATE_RE.match(dep_name):
                errors.append(
                    f"forbidden dependency `{dep_name}` declared by `{name}`"
                )
    return errors


def check_vocabulary() -> list[str]:
    errors: list[str] = []
    matched_legacy: set[str] = set()

    for rs_path in sorted((ROOT / "crates").glob("*/src/**/*.rs")):
        rel = rs_path.relative_to(ROOT)
        non_test = strip_test_modules(rs_path.read_text(encoding="utf-8"))
        for lineno, line in enumerate(non_test.splitlines(), start=1):
            stripped = line.strip()
            if stripped.startswith("//"):
                continue
            candidates: list[tuple[str, str]] = []
            if m := PUB_ITEM_RE.match(line):
                candidates.append(("pub item", m.group(1)))
            elif m := PUB_FIELD_RE.match(line):
                candidates.append(("pub field", m.group(1)))
            for m in CSS_CLASS_RE.finditer(line):
                candidates.append(("CSS class", f".{m.group(1)}"))
            for m in HTML_CLASS_RE.finditer(line):
                for cls in m.group(1).split():
                    if cls.startswith("w-"):
                        candidates.append(("HTML class", cls))
            for m in CSS_VAR_RE.finditer(line):
                candidates.append(("CSS var", f"--{m.group(1)}"))
            for m in DATA_ATTR_RE.finditer(line):
                candidates.append(("data attr", m.group(1)))

            for kind, ident in candidates:
                banned = find_banned_term(ident)
                if banned is None:
                    continue
                if ident in LEGACY_ALLOWLIST:
                    matched_legacy.add(ident)
                    continue
                errors.append(
                    f"{rel}:{lineno}: forbidden domain term `{banned}` in {kind} `{ident}`"
                )

    stale = sorted(LEGACY_ALLOWLIST - matched_legacy)
    for item in stale:
        errors.append(
            f"stale LEGACY_ALLOWLIST entry `{item}` no longer present; remove it"
        )
    return errors


def main() -> int:
    dep_errors = check_dependency_graph()
    vocab_errors = check_vocabulary()
    all_errors = dep_errors + vocab_errors
    if all_errors:
        for err in all_errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1
    print("neutrality check passed (0 forbidden deps, 0 forbidden API/CSS terms)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
