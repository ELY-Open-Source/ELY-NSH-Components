"""Structural similarity of components (A7): parent-child path n-grams of their render trees, as multisets.
usage: python tools/similarity.py [NNNN-NNNN]   pairs above the threshold, of the batch against the library
"""
import functools
import json
import os
import subprocess
import sys
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path

import source

THRESHOLD = 0.8
NGRAM = 3


@dataclass
class Node:
    label: str
    children: list = field(default_factory=list)


def node(data):
    return Node(data["label"], [node(child) for child in data["children"]])


@functools.cache
def scanner():
    """tools/scan, built once per run."""
    subprocess.run(["cargo", "build", "-q", "-p", "ely-scan"], cwd=source.ROOT, check=True)
    metadata = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=source.ROOT, check=True,
                              capture_output=True, text=True).stdout
    return Path(json.loads(metadata)["target_directory"]) / "debug" / ("ely-scan.exe" if os.name == "nt" else "ely-scan")


def scan(found):
    """Render trees of `found` by number, read by tools/scan, and what it could not read."""
    payload = [{"crate": source.crate_of(c.path), "name": c.name, "source": c.source} for c in found]
    run = subprocess.run([scanner()], input=json.dumps(payload), capture_output=True, text=True, encoding="utf-8",
                         cwd=source.ROOT)
    if run.returncode != 0:
        raise RuntimeError(f"tools/scan failed:\n{run.stderr}")
    results = json.loads(run.stdout)
    trees = {c.number: [node(root) for root in r["tree"]] for c, r in zip(found, results)}
    errors = [f"{c.path.relative_to(source.ROOT).as_posix()}: {e}" for c, r in zip(found, results) for e in r["errors"]]
    return trees, errors


def shingles(roots):
    """Every parent-child path of up to `NGRAM` labels, ending at each node, counted."""
    counts = Counter()

    def walk(node, path):
        path = (*path, node.label)
        for n in range(1, min(NGRAM, len(path)) + 1):
            counts[path[-n:]] += 1
        for child in node.children:
            walk(child, path)

    for root in roots:
        walk(root, ())
    return counts


def similarity(a, b):
    total = sum((a | b).values())
    return sum((a & b).values()) / total if total else 0.0


def profiles(trees):
    return {number: shingles(roots) for number, roots in trees.items()}


def similar(profiles, batch=None):
    """Pairs above `THRESHOLD`, with their similarity; only pairs touching `batch` when given."""
    sizes = {n: sum(p.values()) for n, p in profiles.items()}
    numbers = sorted(profiles, key=lambda n: sizes[n])
    pairs = []
    for i, a in enumerate(numbers):
        for b in numbers[i + 1:]:
            if sizes[a] < THRESHOLD * sizes[b]:
                break
            if batch is not None and a not in batch and b not in batch:
                continue
            if (score := similarity(profiles[a], profiles[b])) > THRESHOLD:
                pairs.append((min(a, b), max(a, b), score))
    return sorted(pairs)


def batch_of(text):
    """Numbers of `NNNN-NNNN[,NNNN…]`: ranges and single numbers, comma separated."""
    numbers = set()
    for part in text.split(","):
        first, _, last = part.partition("-")
        numbers |= set(range(int(first), int(last or first) + 1))
    return numbers


def main():
    found = source.components()
    names = {c.number: c.name for c in found}
    trees, errors = scan(found)
    pairs = similar(profiles(trees), batch_of(sys.argv[1]) if len(sys.argv) > 1 else None)
    for error in errors:
        print(error)
    for a, b, score in pairs:
        print(f"{a:04} {names[a]} ~ {b:04} {names[b]}: {score:.2f}")
    print(f"{len(errors)} 处渲染树无法读取，{len(pairs)} 对相似度 > {THRESHOLD} 未合并")
    sys.exit(1 if pairs or errors else 0)


if __name__ == "__main__":
    main()
