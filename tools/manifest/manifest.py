#!/usr/bin/env python3
"""Builds manifest.json from the component list and the crate's sources, and runs acceptance check #1."""

from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LIST = ROOT / "ELY-NSH组件清单-2640.txt"
SOURCES = ROOT / "crates" / "ely-nsh" / "src"
MANIFEST = ROOT / "manifest.json"
DEMOS = ROOT / "apps" / "gallery" / "demos"
TESTS = ROOT / "apps" / "gallery" / "tests"
CATALOG = ROOT / "apps" / "gallery" / "catalog.ts"
TOTAL = 2640
LAST_BASE = 360
ENTRY = re.compile(r"^(\d{4})  (\w+)\s+(.+)$")
SECTION = re.compile(r"^## (.+?) · ")
BASE_CALL = re.compile(r"\bbase::(\w+)\s*\(")
TEST_MODULE = re.compile(r"#\[cfg\(test\)\]\s*mod \w+\s*(?=\{)")
TEST_FILE = re.compile(r"#\[cfg\(test\)\]\s*mod (\w+)\s*;")
ALIAS = re.compile(r"\balias!\(\s*(\w+)\s*,[^;]*?(\w+)\s*\)\s*;")
COMPONENT = re.compile(r"#\[component[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*pub fn (\w+)\s*\(")
RAW_STRING = re.compile(r'(?<![\w])[bc]?r(#*)"')
CHAR = re.compile(r"(?<![\w])b?'(?:\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'")


@dataclass(frozen=True)
class Listed:
    id: str
    name: str
    domain: str


def log(message: str) -> None:
    print(f"manifest: {message}", file=sys.stderr, flush=True)


def read_list() -> list[Listed]:
    listed, domain = [], None
    for line in LIST.read_text(encoding="utf-8").splitlines():
        if section := SECTION.match(line):
            domain = section.group(1)
        elif entry := ENTRY.match(line):
            if domain is None:
                raise SystemExit(f"manifest: entry {entry.group(1)} before any section")
            listed.append(Listed(entry.group(1), entry.group(2), domain))
    if len(listed) != TOTAL:
        raise SystemExit(f"manifest: the list has {len(listed)} entries, expected {TOTAL}")
    return listed


def snake(name: str) -> str:
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "_", name).lower()


def strip_code(source: str) -> str:
    """Blanks comments, strings and char literals in one left-to-right pass, as Rust's lexer reads them."""
    out, at, end = [], 0, len(source)
    while at < end:
        if source.startswith("//", at):
            line_end = source.find("\n", at)
            at = end if line_end < 0 else line_end
        elif source.startswith("/*", at):
            depth, at = 1, at + 2
            while depth:
                if at >= end:
                    raise SystemExit("manifest: unterminated block comment")
                step = 2 if source.startswith(("/*", "*/"), at) else 1
                depth += {"/*": 1, "*/": -1}.get(source[at : at + 2], 0)
                at += step
            out.append(" ")
        elif raw := RAW_STRING.match(source, at):
            close = source.find('"' + raw.group(1), raw.end())
            if close < 0:
                raise SystemExit("manifest: unterminated raw string")
            at = close + 1 + len(raw.group(1))
            out.append('""')
        elif source[at] == '"':
            at += 1
            while at < end and source[at] != '"':
                at += 2 if source[at] == "\\" else 1
            if at >= end:
                raise SystemExit("manifest: unterminated string")
            at += 1
            out.append('""')
        elif char := CHAR.match(source, at):
            at = char.end()
            out.append("' '")
        else:
            out.append(source[at])
            at += 1
    return "".join(out)


def body_at(source: str, start: int) -> str:
    """The brace-matched body of the function whose signature starts at `start`."""
    open_at = source.index("{", start)
    depth = 0
    for at in range(open_at, len(source)):
        depth += {"{": 1, "}": -1}.get(source[at], 0)
        if depth == 0:
            return source[open_at : at + 1]
    raise SystemExit(f"manifest: unbalanced braces after offset {start}")


def without_tests(source: str) -> str:
    """Drops `#[cfg(test)] mod … { … }` blocks: test code is no component's."""
    while match := TEST_MODULE.search(source):
        body = body_at(source, match.end())
        source = source[: match.start()] + source[source.index(body, match.end()) + len(body) :]
    return source


def read_source(path: Path) -> str:
    return without_tests(strip_code(path.read_text(encoding="utf-8")))


def source_files() -> list[Path]:
    """The crate's files, without those of out-of-line `#[cfg(test)] mod x;` modules."""
    paths = sorted(SOURCES.rglob("*.rs"))
    tests: set[Path] = set()
    for path in paths:
        home = path.parent if path.name in ("lib.rs", "mod.rs", "main.rs") else path.with_suffix("")
        for name in TEST_FILE.findall(strip_code(path.read_text(encoding="utf-8"))):
            tests.add(home / f"{name}.rs")
            tests.add(home / name)
    return [p for p in paths if not any(p == t or t in p.parents for t in tests)]


@dataclass(frozen=True)
class Found:
    path: Path
    deps: list[str]
    alias_of: str | None


def components(base: list[str]) -> dict[str, Found]:
    """Every `#[component]` and `alias!` in the crate: its file, the base components it builds through `base::`, its target."""
    builders = {snake(name): name for name in base}
    found: dict[str, Found] = {}

    def add(name: str, item: Found) -> None:
        if name in found:
            raise SystemExit(f"manifest: {name} is defined in {found[name].path} and {item.path}")
        found[name] = item

    aliases = []
    for path in source_files():
        source = read_source(path)
        for match in COMPONENT.finditer(source):
            name = match.group(1)
            calls = BASE_CALL.findall(body_at(source, match.end()))
            strange = sorted(set(calls) - set(builders))
            if strange:
                raise SystemExit(f"manifest: {name} calls base::{strange[0]}, which is no base component")
            add(name, Found(path, sorted({builders[call] for call in calls} - {name}), None))
        aliases += [(path, m.group(1), m.group(2)) for m in ALIAS.finditer(source)]
    for path, target, name in aliases:
        if target not in found or found[target].alias_of:
            raise SystemExit(f"manifest: alias {name} names {target}, which is no component")
        add(name, Found(path, found[target].deps, target))
    return found


def relative(path: Path) -> str | None:
    return path.relative_to(ROOT).as_posix() if path.is_file() else None


def build() -> list[dict]:
    listed = read_list()
    base = [entry.name for entry in listed if int(entry.id) <= LAST_BASE]
    found = components(base)
    known = {entry.name for entry in listed}
    unknown = sorted(set(found) - known)
    if unknown:
        raise SystemExit(f"manifest: components not on the list: {', '.join(unknown)}")
    manifest = []
    for entry in listed:
        if entry.name not in found:
            continue
        item = found[entry.name]
        manifest.append(
            {
                "id": entry.id,
                "name": entry.name,
                "domain": entry.domain,
                "deps": item.deps,
                "alias_of": item.alias_of,
                "source": relative(item.path),
                "demo": relative(DEMOS / f"{entry.name}.tsx"),
                "test": relative(TESTS / f"{entry.name}.test.tsx"),
            }
        )
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    CATALOG.write_text(catalog(manifest), encoding="utf-8")
    log(f"{len(manifest)} of {TOTAL} components written to {MANIFEST.name} and {CATALOG.name}")
    return manifest


def catalog(manifest: list[dict]) -> str:
    """The gallery's index: every manifest entry, its demo loaded when first shown."""
    rows = []
    for item in manifest:
        demo = f'() => import("./demos/{item["name"]}")' if item["demo"] else "null"
        rows.append(f'  {{ id: "{item["id"]}", name: "{item["name"]}", domain: "{item["domain"]}", demo: {demo} }},')
    return "\n".join(
        [
            "// Generated by tools/manifest/manifest.py from manifest.json.",
            'import type { JSX } from "nsh";',
            "",
            "export interface Entry {",
            "  id: string;",
            "  name: string;",
            "  domain: string;",
            "  demo: (() => Promise<{ default: () => JSX.Element }>) | null;",
            "}",
            "",
            "export const catalog: Entry[] = [",
            *rows,
            "];",
            "",
        ]
    )


def check() -> int:
    """Acceptance #1: 2640 entries, the same names as the list, each under its own number."""
    listed = {entry.name: entry for entry in read_list()}
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    names = [item["name"] for item in manifest]
    missing = sorted(set(listed) - set(names), key=lambda n: listed[n].id)
    extra = sorted(set(names) - set(listed))
    duplicated = sorted({n for n in names if names.count(n) > 1})
    renumbered = [i["name"] for i in manifest if i["name"] in listed and i["id"] != listed[i["name"]].id]
    failures = {
        f"entries {len(manifest)} != {TOTAL}": len(manifest) != TOTAL,
        f"missing {len(missing)}: {' '.join(missing[:20])}": bool(missing),
        f"not on the list: {' '.join(extra)}": bool(extra),
        f"duplicated: {' '.join(duplicated)}": bool(duplicated),
        f"wrong number: {' '.join(renumbered)}": bool(renumbered),
    }
    failed = [message for message, bad in failures.items() if bad]
    for message in failed:
        log(f"#1 FAIL {message}")
    if not failed:
        log(f"#1 PASS {TOTAL} entries, name difference empty")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("build", "check"))
    args = parser.parse_args()
    if args.command == "build":
        build()
        return 0
    return check()


if __name__ == "__main__":
    sys.exit(main())
