#!/usr/bin/env python3
"""Builds manifest.json from the component list and the crate (through `ely-checks scan`), and runs acceptance #1."""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LIST = ROOT / "ELY-NSH组件清单-2640.txt"
MANIFEST = ROOT / "manifest.json"
DEMOS = ROOT / "apps" / "gallery" / "demos"
TESTS = ROOT / "apps" / "gallery" / "tests"
CATALOG = ROOT / "apps" / "gallery" / "catalog.ts"
TOTAL = 2640
LAST_BASE = 360
ENTRY = re.compile(r"^(\d{4})  (\w+)\s+(.+)$")
SECTION = re.compile(r"^## (.+?) · ")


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


@dataclass(frozen=True)
class Found:
    path: Path
    deps: list[str]
    alias_of: str | None


def scan() -> list[dict]:
    """The crate's components as `ely-checks scan` reads them from the compiled module tree (A39)."""
    done = subprocess.run(["cargo", "run", "-q", "-p", "ely-checks", "--", "scan"], cwd=ROOT, capture_output=True,
                          text=True, encoding="utf-8")
    if done.returncode != 0:
        raise SystemExit(f"manifest: ely-checks scan failed: {done.stderr.strip()}")
    return json.loads(done.stdout)


def deps_of(names: list[str], style: list[str], base: list[str], own: str) -> list[str]:
    """The base components behind a file's `base::` names and its style-layer imports (`module::name`): a constructor (`knob`) or a type (`Knob`, `KnobProps`), imported from that component's own module; other style imports are helpers."""
    known = {snake(n): n for n in base} | {f"{n}{s}": n for n in base for s in ("", "Props", "Variant", "Event")}
    strange = sorted(set(names) - set(known))
    if strange:
        raise SystemExit(f"manifest: {own} names base::{strange[0]}, which is no base component")
    imported = [name for module, _, name in (s.partition("::") for s in style) if name in known and module == snake(known[name])]
    return sorted({known[name] for name in [*names, *imported]} - {own})


def components(base: list[str]) -> dict[str, Found]:
    """Every `#[component]` and `alias!` in the crate: its file, the base components its file names, its target."""
    found: dict[str, Found] = {}
    scan_items = scan()
    for item in scan_items:
        name = item["name"]
        if name in found:
            raise SystemExit(f"manifest: {name} is defined in {found[name].path} and {item['source']}")
        found[name] = Found(ROOT / item["source"], deps_of(item["base"], item["style"], base, name), item["alias_of"])
    neighbours = {(item["source"], snake(item["name"])): item["name"] for item in scan_items if not item["alias_of"]}
    for item in scan_items:
        built = {neighbours[(item["source"], c)] for c in item["calls"] if (item["source"], c) in neighbours} - {item["name"]}
        own = found[item["name"]]
        found[item["name"]] = Found(own.path, sorted(set(own.deps) | (built & set(base))), own.alias_of)
    for name, item in found.items():
        if item.alias_of and (item.alias_of not in found or found[item.alias_of].alias_of):
            raise SystemExit(f"manifest: alias {name} names {item.alias_of}, which is no component")
    return found


def relative(path: Path) -> str | None:
    return path.relative_to(ROOT).as_posix() if path.is_file() else None


def build(out: Path | None = None) -> list[dict]:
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
    written = (MANIFEST, CATALOG) if out is None else (out / MANIFEST.name, out / CATALOG.name)
    written[0].write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
    written[1].write_text(catalog(manifest), encoding="utf-8", newline="\n")
    log(f"{len(manifest)} of {TOTAL} components written to {written[0]} and {written[1]}")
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
    parser.add_argument("--out", type=Path, help="build: the directory to write manifest.json and catalog.ts to")
    args = parser.parse_args()
    if args.command == "build":
        build(args.out)
        return 0
    return check()


if __name__ == "__main__":
    sys.exit(main())
