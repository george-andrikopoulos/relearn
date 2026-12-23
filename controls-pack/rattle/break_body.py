#!/usr/bin/env python3
"""break_body.py PACKAGE   Run at the workspace root. Would a lazy body be proved too?

[R:break-the-body-to-test-the-contract] Each function that has an `ensures` and a return type with a lazy value
(`None`, `0`, `1`, `true`, `false`, `Some` of those) gets that value for a body, one crate for each, in the
directory `broken_bodies`, which is removed at the end. A proof of one means that the contract does not say what
was meant, or that no caller can meet its `requires`.
0 every lazy body was refused / 1 one was proved / 2 could not check
"""
import pathlib
import re
import shutil
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from rattle_build import build
from rattle_gate import CLAUSE, Source, closing

INT = re.compile(r"[iu](?:8|16|32|64|128|size)$")


def lazy(kind):
    kind = kind.strip()
    if INT.match(kind):
        return ["0", "1"]
    if kind == "bool":
        return ["false", "true"]
    m = re.fullmatch(r"Option<(.*)>", kind)
    return ["None"] + [f"Some({v})" for v in lazy(m.group(1))] if m else []


def mutants(src):
    """(function, lazy body, the whole text with it)."""
    for name, at, _, clauses in src.functions():
        if not any(k.startswith("ensures") for k, _ in clauses):
            continue
        i, first = at, None
        while src.code[i] not in "{;":
            k = CLAUSE.match(src.code, i)
            if k and first is None:
                first = i
            i = closing(src.code, k.end() - 1) if k else i + 1
        kind = re.search(r"->\s*(.*?)\s*$", src.code[at:first], re.S)
        if src.code[i] == ";" or not kind:
            continue
        end = closing(src.code, i)
        body = " ".join(src.code[i + 1 : end - 1].split())
        for v in lazy(kind.group(1)):
            if v != body:
                yield name, v, src.text[:i] + "{ " + v + " }" + src.text[end:]


def main(package):
    home, out = pathlib.Path(package), pathlib.Path("broken_bodies")
    if out.exists():
        raise ValueError("broken_bodies exists already")
    made = {}
    try:
        for f in sorted((home / "src").rglob("*.rt")):
            for name, v, text in mutants(Source(str(f), f.read_text(encoding="utf-8"))):
                to = out / f"m{len(made)}"
                shutil.copytree(home, to)
                (to / f.relative_to(home)).write_text(text, encoding="utf-8", newline="\n")
                rule = re.search(r'rattle_(?:library|binary)\(\s*name\s*=\s*"([^"]+)"', (to / "BUILD.bazel").read_text())
                made[f"//{to.as_posix()}:{rule.group(1)}"] = (f, name, v)
        if not made:
            raise ValueError("no function has an `ensures` and a result with a lazy value")
        got = build(out / "log", list(made))
        log = (out / "log").read_text(encoding="utf-8")
    finally:
        shutil.rmtree(out, ignore_errors=True)
    bad = 0
    for label, (f, name, v) in made.items():
        path = label.split(":")[0].removeprefix("//")
        if label not in got or (not got[label] and f"--> {path}/" not in log):
            raise ValueError(f"`{name}` with the body `{v}` got no answer from the prover")
        if got[label]:
            bad += 1
            print(f"{f}: break-the-body: `{name}` is proved with the body `{v}` too")
    print(f"break-the-body: {len(made)} lazy bodies, {bad} proved")
    return 1 if bad else 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1]))
    except (OSError, ValueError, IndexError, AttributeError) as e:
        print(f"break_body: could not check: {type(e).__name__}: {e}", file=sys.stderr)
        sys.exit(2)
