"""The gate a batch of components passes before it is committed: manifest, similarity against the library, checks, tests.
usage: python tools/gate.py NNNN-NNNN[,NNNN…]
"""
import json
import re
import subprocess
import sys

import ci
import perf
import similarity
import source

# Checks that hold for the whole library at every batch; the others are counted for the batch alone.
ALWAYS = {1, 2, 3, 5, 7, 9}


def scenario(record):
    """The perf scenario file of a main component; aliases share their main component's (A15)."""
    path = perf.PERF / f"{source.snake(record['name'])}.test.ts"
    return None if record["aliasOf"] else path


def names(path, record):
    """Scenarios in `path` named for `record` ("NNNN Name …"); none if the file is missing."""
    if not path.exists():
        return []
    return [n for n in re.findall(r'measure\(app, "([^"]+)"', path.read_text(encoding="utf-8"))
            if n.split()[:2] == [record["number"], record["name"]]]


def check_batch(batch, records):
    """Members of `batch` the manifest lacks a source, demo or test for, or main components without a perf scenario."""
    by_number, failures = {int(r["number"]): r for r in records}, []
    for n in sorted(batch):
        record = by_number[n]
        lacks = [k for k in ("source", "demo", "test") if not record[k]]
        if (path := scenario(record)) and not names(path, record):
            lacks.append("perf")
        if lacks:
            failures.append(f"{n:04} {record['name']} 缺 {'、'.join(lacks)}")
    return failures


def run(title, command):
    print(f"== {title}: {' '.join(command)}", flush=True)
    return subprocess.run(command, cwd=source.ROOT).returncode == 0


def main():
    batch = similarity.batch_of(sys.argv[1])
    cargo = subprocess.run(["cargo", "-V"], capture_output=True, text=True, check=True).stdout.strip()
    print(f"== cargo: {cargo}", flush=True)
    if "huacnlee/cargo" not in cargo:
        sys.exit("cargo 不是 huacnlee/cargo（https://huacnlee.github.io/cargo/）；重跑其 install.ps1 或 install.sh")
    failed = [] if run("组合生成", [sys.executable, "tools/compose.py", "--check"]) else ["组合生成"]
    failed += [] if run("manifest", [sys.executable, "tools/manifest.py"]) else ["manifest"]
    records = json.loads(source.MANIFEST.read_text(encoding="utf-8"))
    results, lints = ci.run()
    checks = [(f"本批 {ci.TITLES[4]}", check_batch(batch, records)), ("§9 lint", lints)]
    checks += [(f"{r.number} {ci.TITLES[r.number]}", r.failures) for r in results if r.number in ALWAYS]
    for title, failures in checks:
        ci.report(title, failures)
        if failures:
            failed.append(title)
    cli = source.nsh()
    steps = (
        ("工具测试", [sys.executable, "-m", "unittest", "discover", "-s", "tools", "-p", "test_*.py"]),
        ("Rust 测试", ["cargo", "test", "--workspace"]),
        ("类型检查", [cli, "check", "."]),
        ("TSX 测试", [cli, "test", "."]),
    )
    failed += [title for title, command in steps if not run(title, command)]
    print(f"门禁未通过：{'、'.join(failed)}" if failed else "门禁通过")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
