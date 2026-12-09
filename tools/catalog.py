"""Parse the closed component list into catalog/catalog.json.
usage: python tools/catalog.py
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "ELY-NSH-UI-组件清单-2640.txt"
TARGET = ROOT / "catalog" / "catalog.json"
TOTAL = 2640

ENTRY = re.compile(r"^(\d{4})  ([A-Z][A-Za-z0-9]*) +(\S.*)$")
DOMAIN = re.compile(r"^【(.+)】 (\d+) 个$")
SUBCATEGORY = re.compile(r"^## (.+) · (.+)（(\d+)）$")
SUMMARY = re.compile(r"^  (\S.*\S)  (\d+)$")
RULE = "=" * 48
END = f"-- END · {TOTAL} --"
HEADER_LINES = 4


def parse(text):
    lines = text.splitlines()
    summary, entries = {}, []
    domain = subcategory = None
    declared_domains, declared_subcategories = {}, {}
    ended = False
    for number, line in enumerate(lines, 1):
        if number <= HEADER_LINES or line in ("", RULE, "领域汇总："):
            continue
        if ended:
            raise ValueError(f"line {number}: text after the end marker")
        if line == END:
            ended = True
        elif m := SUMMARY.match(line):
            summary[m[1]] = int(m[2])
        elif m := DOMAIN.match(line):
            domain, subcategory = m[1], None
            declared_domains[domain] = int(m[2])
        elif m := SUBCATEGORY.match(line):
            if m[1] != domain:
                raise ValueError(f"line {number}: subcategory of {m[1]} under {domain}")
            subcategory = m[2]
            declared_subcategories[(domain, subcategory)] = int(m[3])
        elif m := ENTRY.match(line):
            if subcategory is None:
                raise ValueError(f"line {number}: entry outside a subcategory")
            entries.append({"number": m[1], "name": m[2], "zh": m[3], "domain": domain, "subcategory": subcategory, "line": number})
        else:
            raise ValueError(f"line {number}: unrecognized: {line!r}")
    if not ended:
        raise ValueError("end marker missing")
    check(entries, summary, declared_domains, declared_subcategories)
    return entries


def check(entries, summary, declared_domains, declared_subcategories):
    if [e["number"] for e in entries] != [f"{i:04d}" for i in range(1, TOTAL + 1)]:
        raise ValueError(f"numbers are not 0001..{TOTAL} in order")
    names = [e["name"] for e in entries]
    if len(set(names)) != len(names):
        raise ValueError("duplicate names: " + ", ".join(sorted({n for n in names if names.count(n) > 1})))
    if summary != declared_domains:
        raise ValueError("domain summary differs from domain headers")
    for domain, count in declared_domains.items():
        actual = sum(e["domain"] == domain for e in entries)
        if actual != count:
            raise ValueError(f"{domain}: {actual} entries, header says {count}")
    for (domain, subcategory), count in declared_subcategories.items():
        actual = sum(e["domain"] == domain and e["subcategory"] == subcategory for e in entries)
        if actual != count:
            raise ValueError(f"{domain} · {subcategory}: {actual} entries, header says {count}")


def main():
    entries = parse(SOURCE.read_text(encoding="utf-8"))
    TARGET.parent.mkdir(exist_ok=True)
    out = [{k: e[k] for k in ("number", "name", "zh", "domain", "subcategory")} for e in entries]
    TARGET.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"{len(out)} components -> {TARGET.relative_to(ROOT)}")


if __name__ == "__main__":
    sys.exit(main())
