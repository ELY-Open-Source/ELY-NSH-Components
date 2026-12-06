"""Prints, and exits with 3 on, each run of Python comments longer than one line, read by Python's own tokenizer, as `<file>:<line>: a comment of <n> lines`."""

from __future__ import annotations

import sys
import tokenize
from pathlib import Path

BETWEEN = {tokenize.NL, tokenize.NEWLINE, tokenize.INDENT, tokenize.DEDENT}


def runs(path: Path) -> list[str]:
    found = []
    start = last = None
    adjacent = False
    with path.open("rb") as source:
        for token in tokenize.tokenize(source.readline):
            if token.type == tokenize.COMMENT:
                line = token.start[0]
                if line == 1 and token.string.startswith("#!"):
                    continue
                if adjacent and last is not None and line == last + 1:
                    last = line
                else:
                    if start is not None and last > start:
                        found.append(f"{path.as_posix()}:{start}: a comment of {last - start + 1} lines")
                    start = last = line
                adjacent = True
            elif token.type not in BETWEEN:
                adjacent = False
    if start is not None and last > start:
        found.append(f"{path.as_posix()}:{start}: a comment of {last - start + 1} lines")
    return found


def main() -> int:
    found = [problem for name in sys.argv[1:] for problem in runs(Path(name))]
    for problem in found:
        print(problem)
    return 3 if found else 0


if __name__ == "__main__":
    sys.exit(main())
