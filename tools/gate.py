"""The gate a batch of components passes before it is committed: manifest, similarity against the library, checks, tests.
usage: python tools/gate.py NNNN-NNNN
"""
import json
import os
import subprocess
import sys

import ci
import similarity
import source

# Checks that hold for the whole library at every batch; the others are counted for the batch alone.
ALWAYS = {1, 2, 3, 5, 7, 9}
NSH = [os.path.join(os.environ.get("LOCALAPPDATA", ""), "nsh", "bin", "nsh"), "nsh"]


def check_batch(batch, records):
    """Members of `batch` the manifest lacks a source, demo or test for."""
    by_number = {int(r["number"]): r for r in records}
    return [f"{n:04} {by_number[n]['name']} 缺 {'、'.join(k for k in ('source', 'demo', 'test') if not by_number[n][k])}"
            for n in sorted(batch) if not all(by_number[n][k] for k in ("source", "demo", "test"))]


def nsh():
    for candidate in NSH:
        if subprocess.run([candidate, "--version"], capture_output=True).returncode == 0:
            return candidate
    raise FileNotFoundError("nsh CLI not found")


def run(title, command):
    print(f"== {title}: {' '.join(command)}", flush=True)
    return subprocess.run(command, cwd=source.ROOT).returncode == 0


def main():
    batch = similarity.batch_of(sys.argv[1])
    failed = [] if run("manifest", [sys.executable, "tools/manifest.py"]) else ["manifest"]
    records = json.loads(source.MANIFEST.read_text(encoding="utf-8"))
    results, lints = ci.run()
    checks = [(f"本批 {ci.TITLES[4]}", check_batch(batch, records)), ("§9 lint", lints)]
    checks += [(f"{r.number} {ci.TITLES[r.number]}", r.failures) for r in results if r.number in ALWAYS]
    for title, failures in checks:
        ci.report(title, failures)
        if failures:
            failed.append(title)
    cli = nsh()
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
