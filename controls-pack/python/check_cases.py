"""Run every tool with the pack's own configuration over cases/, and compare with what the cases say.

`# HIT tool:id ...`  each of these must be reported on this very line, by this tool, under this id.
`# MISSED why`       no tool may report the line: the gap that controls.tsv admits to, kept true by a run.
A clean file must be silent under every tool at once. Every test in hit_test.py must fail with the text that
its docstring gives, and every test in clean_test.py must pass.

One line per tag. 0 all as the cases say / 1 a disagreement / 2 a tool is missing or broke.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import defaultdict
from importlib.metadata import PackageNotFoundError, version
from pathlib import Path

HERE = Path(__file__).resolve().parent
type Where = tuple[str, int]
type Reports = dict[Where, set[str]]


class Broken(Exception):
    """A tool did not give a verdict."""


def tool(name: str) -> str:
    found = shutil.which(name, path=str(Path(sys.executable).parent)) or shutil.which(name)
    if found is None:
        raise Broken(f"{name} is not installed: see tools.txt")
    return found


def versions() -> None:
    for line in (HERE / "tools.txt").read_text(encoding="utf-8").split():
        name, _, want = line.partition("==")
        try:
            got = version(name)
        except PackageNotFoundError as missing:
            raise Broken(f"{name}=={want} is not installed") from missing
        if got != want:
            print(f"note: {name} is {got}, the pack was tried with {want}")


def run(command: list[str], ok: tuple[int, ...] = (0, 1)) -> str:
    done = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", cwd=HERE, env=environment())
    if done.returncode not in ok:
        raise Broken(f"{Path(command[0]).name} exited with {done.returncode}: {(done.stderr or done.stdout)[-600:]}")
    return done.stdout


def environment() -> dict[str, str]:
    return {**os.environ, "MYPY_CACHE_DIR": tempfile.gettempdir() + "/typed_lint", "HYPOTHESIS_STORAGE_DIRECTORY": tempfile.gettempdir() + "/hypothesis", "PYTHONPATH": str(HERE), "MYPYPATH": str(HERE), "PYTHONUTF8": "1"}


def static(folder: Path) -> Reports:
    got: Reports = defaultdict(set)

    def add(path: str, line: str | int, name: str) -> None:
        got[Path(path).stem, int(line)].add(name)

    for r in json.loads(run([tool("ruff"), "check", "--no-cache", "--config", "ruff.toml", "--output-format=json", str(folder)])):
        add(r["filename"], r["location"]["row"], f"ruff:{r['code'] or r['name']}")
    out = run([sys.executable, "-m", "mypy", "--config-file", "mypy.ini", "--no-error-summary", "--cache-dir", os.devnull, str(folder)])
    for path, line, name in re.findall(r"^(.+?):(\d+): error: .*\[([a-z-]+)\]$", out, re.M):
        add(path, line, f"mypy:{name}")
    out = run([sys.executable, "-m", "typed_lint", str(folder)])
    for path, line, name in re.findall(r"^(.+?):(\d+): ([a-z-]+): ", out, re.M):
        add(path, line, f"typed:{name}")
    out = run([sys.executable, "-m", "flake8", "--config", ".flake8", str(folder)])
    for path, line, name in re.findall(r"^(.+?):(\d+):\d+: (\w+) ", out, re.M):
        add(path, line, f"flake8:{name}")
    return got


def compare(tag: str, stem: str, source: str, got: Reports) -> tuple[list[str], int]:
    wrong, wanted = list[str](), 0
    for number, line in enumerate(source.splitlines(), 1):
        have = got.get((stem, number), set())
        want = set(re.sub(r".*# HIT", "", line).split()) if "# HIT" in line else set[str]()
        wanted += len(want)
        if missing := want - have:
            wrong.append(f"{tag}/hit.py:{number} not reported: {' '.join(sorted(missing))}; got {sorted(have)}")
        if "# MISSED" in line and have:
            wrong.append(f"{tag}/hit.py:{number} is reported after all: {sorted(have)}")
        if stem.startswith("clean") and have:
            wrong.append(f"{tag}/clean.py:{number} not silent: {sorted(have)}")
    return wrong, wanted


def tests(folder: Path) -> tuple[list[str], int]:
    """Every `def test_` of a hit file fails, with the text in its docstring; every one of a clean file passes."""
    wrong, count = list[str](), 0
    for name in ("hit_test.py", "clean_test.py"):
        path = folder / name
        if not path.exists():
            continue
        out = run([sys.executable, "-m", "pytest", "-c", "pytest.ini", "-p", "no:cacheprovider", "-rA", "--tb=short", str(path)])
        for test, reason in re.findall(r'^def (test_\w+)\(.*?\).*?:\n(?:    """(.*?)""")?', path.read_text(encoding="utf-8"), re.M):
            count += 1
            verdict = "FAILED" if name.startswith("hit") else "PASSED"
            if not re.search(rf"^{verdict} \S*::{test}\b", out, re.M):
                wrong.append(f"{folder.name}/{name}::{test} is not {verdict}")
            section = re.search(rf"^_+ {test} _+$(.*?)(?=^_+ test_|^=+ |\Z)", out, re.M | re.S)
            if verdict == "FAILED" and (not reason or section is None or reason not in section[1]):
                wrong.append(f"{folder.name}/{name}::{test} failed, but not with {reason!r}")
    return wrong, count


def unproved(shown: dict[str, set[str]]) -> list[str]:
    """Rows of controls.tsv whose lint or error code no hit case of that tag names."""
    rows = [line.split("\t") for line in (HERE / "controls.tsv").read_text(encoding="utf-8").splitlines()[1:]]
    rows = [r for r in rows if r[1] in ("lint", "compiler") and r[0][2:] in shown]
    return [f"{r[0]} {r[2]}" for r in rows if r[2].split("[")[0] not in shown[r[0][2:]]]


def main() -> int:
    versions()
    only = set(sys.argv[1:])
    tags = [d for d in sorted((HERE / "cases").iterdir()) if d.is_dir() and (not only or d.name in only)]
    bad, shown = 0, dict[str, set[str]]()
    with tempfile.TemporaryDirectory() as scratch:
        flat = Path(scratch)
        for i, d in enumerate(tags):
            for kind in ("hit", "clean"):
                if (d / f"{kind}.py").exists():
                    shutil.copy(d / f"{kind}.py", flat / f"{kind}_{i}.py")
        got = static(flat)
        for i, d in enumerate(tags):
            wrong, wanted = list[str](), 0
            for kind in ("hit", "clean"):
                if (d / f"{kind}.py").exists():
                    more, n = compare(d.name, f"{kind}_{i}", (d / f"{kind}.py").read_text(encoding="utf-8"), got)
                    wrong, wanted = wrong + more, wanted + n
            marks = re.findall(r"# HIT (.*)", (d / "hit.py").read_text(encoding="utf-8")) if (d / "hit.py").exists() else []
            shown[d.name] = set(" ".join(marks).split())
            more, ran = tests(d)
            wrong += more
            bad += bool(wrong)
            print(f"{'FAIL' if wrong else 'ok  '} {d.name}: {wanted} reports named, {ran} tests")
            for w in wrong:
                print(f"       {w}")
    for row in (rows := unproved(shown)):
        print(f"FAIL controls.tsv: no case shows {row}")
    print(f"{len(tags) - bad} of {len(tags)} rules as their cases say")
    return int(bool(bad or rows))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Broken as problem:
        print(f"UNCHECKED: {problem}", file=sys.stderr)
        sys.exit(2)
