"""Reports imports and module-level functions and classes that no Python file of the same directory reads."""

from __future__ import annotations

import ast
import sys
from pathlib import Path


def names_read(tree: ast.AST) -> set[str]:
    read = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Name) and not isinstance(node.ctx, ast.Store):
            read.add(node.id)
        elif isinstance(node, ast.Attribute):
            read.add(node.attr)
        elif isinstance(node, ast.Constant) and isinstance(node.value, str):
            read.update(node.value.replace(".", " ").split())
    return read


def exported(tree: ast.Module) -> set[str]:
    for node in tree.body:
        if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "__all__" for t in node.targets):
            return {e.value for e in ast.walk(node.value) if isinstance(e, ast.Constant)}
    return set()


def unused(paths: list[Path]) -> list[str]:
    trees = {path: ast.parse(path.read_text(encoding="utf-8"), str(path)) for path in paths}
    found = []
    for path, tree in trees.items():
        own = names_read(tree) | exported(tree)
        for node in tree.body:
            if isinstance(node, (ast.Import, ast.ImportFrom)) and getattr(node, "module", None) != "__future__":
                for alias in node.names:
                    bound = (alias.asname or alias.name).split(".")[0]
                    if bound not in own:
                        found.append(f"{path}:{node.lineno}: import {bound} is unused")
        neighbours = set().union(*(names_read(t) for p, t in trees.items() if p.parent == path.parent))
        for node in tree.body:
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                tested = path.name.startswith("test_") and isinstance(node, ast.ClassDef)
                if not tested and node.name not in neighbours and node.name not in exported(tree):
                    found.append(f"{path}:{node.lineno}: {node.name} is never used")
    return found


if __name__ == "__main__":
    problems = unused([Path(p) for p in sys.argv[1:]])
    for problem in problems:
        print(problem)
    sys.exit(1 if problems else 0)
