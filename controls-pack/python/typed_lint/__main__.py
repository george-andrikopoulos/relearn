"""python -m typed_lint [--config pyproject.toml] [--python EXE] [--only check,...] PATH...

0 nothing found / 1 findings / 2 could not check. One line per finding: path:line: check: message.
Silence one line, with a reason: `# allow[check]: reason`.
"""

from __future__ import annotations

import argparse
import ast
import sys
import traceback
from pathlib import Path

from . import flow, operands, values
from .model import CannotCheck, Config, load


def main() -> int:
    p = argparse.ArgumentParser(prog="typed_lint")
    p.add_argument("paths", nargs="+", type=Path)
    here = Path("pyproject.toml")
    p.add_argument("--config", type=Path, default=here if here.exists() else None, help="default: ./pyproject.toml")
    p.add_argument("--python", help="interpreter whose installed packages mypy reads")
    p.add_argument("--only", default="")
    a = p.parse_args()
    files = load(a.paths, Config.read(a.config) if a.config else Config(), a.python)
    unread = [f.path for f in files if not f.types and any(True for _ in f.walk(ast.Call, ast.BinOp))]
    if not files or unread:
        raise CannotCheck(f"no types for {', '.join(unread[:5]) or 'any file'}")
    for file in files:
        for check in (*values.CHECKS, *flow.CHECKS, *operands.CHECKS):
            check(file)
    flow.across_files(files)
    only = set(filter(None, a.only.split(",")))
    found = [f for file in files for f in file.found if not only or f.check in only]
    for f in sorted(found, key=lambda f: (f.path, f.line, f.check)):
        print(f"{f.path}:{f.line}: {f.check}: {f.message}")
    return int(bool(found))


if __name__ == "__main__":
    try:
        code = main()
    except (CannotCheck, OSError, SyntaxError) as problem:
        print(f"typed_lint: {problem}", file=sys.stderr)
        code = 2
    except Exception:  # a crash is no verdict, and Python would exit with 1, which here means findings
        traceback.print_exc()
        code = 2
    sys.exit(code)
