"""Run every control of this pack over cases/, and compare with what the cases say. Needs Python 3.12 and tools.txt.

`// HIT id ...`    exactly these errors must be reported on this line: `clippy::x`, `binding-lint:x`, a rustc code.
`// MISSED why`    nothing may report the line: the gap that controls.tsv admits to, kept true by a run.
hit.rs             each line as marked. refused_N.rs: does not compile, with the codes named.
clean.rs           compiles, and is silent under every control.
clean.pyi          the stub that the build writes, byte for byte. hit.pyi: one that drifted.
hit_tests.txt      what the tests must print when they run against the extension with the mistakes (demo, feature hit).
                   hit_tests_fork.txt: the same, where a process can fork (not Windows).
                   Against the same extension without them, every test must pass.

One line per tag. 0 all as the cases say / 1 a disagreement / 2 a tool is missing or broke.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASES = HERE / "cases"
type Where = tuple[str, str, int]


class Broken(Exception):
    """A tool did not give a verdict."""


def run(command: list[str], cwd: Path, ok: tuple[int, ...] = (0,), **more: str) -> str:
    env = {**os.environ, "PYO3_PYTHON": sys.executable, "PYTHONUTF8": "1", "MYPY_CACHE_DIR": tempfile.gettempdir() + "/typed_lint", "HYPOTHESIS_STORAGE_DIRECTORY": f"{tempfile.gettempdir()}/hypothesis", "PYTHONDONTWRITEBYTECODE": "1", **more}
    try:
        done = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", errors="replace", cwd=cwd, env=env)
    except FileNotFoundError as missing:
        raise Broken(f"{command[0]} is not installed: see tools.txt") from missing
    if done.returncode not in ok:
        raise Broken(f"{' '.join(command[:3])} exited with {done.returncode}: {(done.stderr or done.stdout)[-900:]}")
    return done.stdout


def place(path: str | Path, line: str | int) -> Where:
    """`tag, file, line` of a file anywhere under the folder of its tag."""
    tag, _, rest = Path(path).resolve().relative_to(CASES).as_posix().partition("/")
    return tag, rest, int(line)


def built() -> str:
    target = json.loads(run(["cargo", "metadata", "--no-deps", "--format-version=1"], HERE / "binding-lint"))["target_directory"]
    run(["cargo", "build", "--release", "--locked"], HERE / "binding-lint")
    return str(Path(target) / "release" / ("binding-lint.exe" if os.name == "nt" else "binding-lint"))


def reports() -> dict[Where, set[str]]:
    got: dict[Where, set[str]] = defaultdict(set)
    lint = built()
    for source in sorted(CASES.glob("*/*.rs")):
        core = source.parent / f"{source.stem}_core"
        options = ["--core", "core_crate", *(["--no-python", str(core)] if core.exists() else [])]
        for path, line, name in re.findall(r"^(.+?):(\d+): ([a-z-]+): ", run([lint, *options, str(source)], HERE, (0, 1)), re.M):
            got[place(path, line)].add(f"binding-lint:{name}")
    # Exit 101 is expected: the hit cases do not pass.
    clippy = ["cargo", "clippy", "--examples", "--keep-going", "--locked", "--message-format=json"]
    for line in run(clippy, CASES, (101,), CLIPPY_CONF_DIR=str(HERE)).splitlines():
        if (m := json.loads(line).get("message")) and m["level"] == "error" and m["code"]:
            span = next(s for s in m["spans"] if s["is_primary"])
            while span["expansion"] and not (CASES / span["file_name"]).exists():
                span = span["expansion"]["span"]
            got[place(CASES / span["file_name"], span["line_start"])].add(m["code"]["code"])
    typed = HERE.parent / "python"
    if not (typed / "typed_lint").exists():
        raise Broken("typed_lint is in the python pack, which belongs beside this one")
    for folder in {p.parent for p in CASES.glob("*/hit.py")}:
        out = run([sys.executable, "-m", "typed_lint", "hit.py", "clean.py"], folder, (0, 1), PYTHONPATH=str(typed))
        for path, line, name in re.findall(r"^(.+?):(\d+): ([a-z-]+): ", out, re.M):
            got[place(folder / path, line)].add(f"typed:{name}")
    return got


def wheel(into: Path, *features: str) -> Path:
    maturin = shutil.which("maturin", path=str(Path(sys.executable).parent)) or "maturin"
    out = into / "wheel"
    run([maturin, "build", "--generate-stubs", "--locked", "-i", sys.executable, *features, "-o", str(out)], HERE / "demo")
    installed = into / "installed"
    with zipfile.ZipFile(next(out.glob("*.whl"))) as z:
        z.extractall(installed)
    return installed


def tests(installed: Path, code: int) -> str:
    path = os.pathsep.join([str(installed), str(HERE / "testing")])
    # A wide terminal, because pytest cuts its summary lines.
    command = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "--tb=short", "--hypothesis-seed=0", "."]
    return run(command, HERE / "testing", (code,), PYTHONPATH=path, COLUMNS="400")


def spoiled(good: Path, to: Path, edit: str) -> str:
    """The tests against a copy of the wheel's files with one thing wrong."""
    shutil.copytree(good, to)
    stub, marker = to / "demo" / "__init__.pyi", to / "demo" / "py.typed"
    text = stub.read_text(encoding="utf-8")
    match edit:
        case "drifted":
            shutil.copy(CASES / "ship-type-stubs-with-the-extension" / "hit.pyi", stub)
        case "no stub":
            stub.unlink()
        case "no marker":
            marker.unlink()
        case "open":
            stub.write_text(text + "\ndef __getattr__(name: str) -> Any: ...\n", encoding="utf-8")
        case "not installed":
            shutil.rmtree(next(to.glob("*.dist-info")))
        case _:
            raise Broken(edit)
    return tests(to, 1)


def unproved(reported: dict[str, set[str]]) -> list[str]:
    """Rows of controls.tsv whose lint or error code no case of that tag shows."""
    rows = [line.split("\t") for line in (HERE / "controls.tsv").read_text(encoding="utf-8").splitlines()[1:]]
    return [f"{r[0]} {r[2]}" for r in rows if r[1] in ("lint", "compiler") and r[2].split("[")[0] not in reported[r[0][2:]]]


def main() -> int:
    got = reports()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as name:
        tmp = Path(name)
        clean = wheel(tmp / "clean")
        tests(clean, 0)
        shipped = (clean / "demo" / "__init__.pyi").read_text(encoding="utf-8")
        drifted = shipped != (CASES / "ship-type-stubs-with-the-extension" / "clean.pyi").read_text(encoding="utf-8")
        hit = wheel(tmp / "hit", "--features", "hit")
        said = tests(hit, 1)
        for n, edit in enumerate(("drifted", "no stub", "no marker", "open", "not installed")):
            said += spoiled(hit, tmp / str(n), edit)
    shown = defaultdict[str, set[str]](set)
    for (tag, _, _), ids in got.items():
        shown[tag] |= ids
    failed = 0
    tags = sorted(p.name for p in CASES.iterdir() if p.is_dir())
    for tag in tags:
        wrong, named = list[str](), 0
        for file in sorted(p for p in (CASES / tag).rglob("*") if p.suffix in (".rs", ".py", ".toml")):
            for n, line in enumerate(file.read_text(encoding="utf-8").splitlines(), 1):
                where = place(file, n)
                mark = re.search(r"(?://|#) HIT (.+)$", line)
                want = set(mark[1].split()) if mark else set[str]()
                named += len(want)
                if want != (said_here := got.pop(where, set[str]())):
                    wrong.append(f"{where[1]}:{n} should say {sorted(want)}, and says {sorted(said_here)}")
        wrong += [f"{w[1]}:{w[2]} unexpected {sorted(ids)}" for w, ids in got.items() if w[0] == tag]
        expected = CASES / tag / "hit_tests.txt"
        expected = [expected, CASES / tag / "hit_tests_fork.txt"] if hasattr(os, "fork") else [expected]
        lines = [x for e in expected if e.exists() for x in e.read_text(encoding="utf-8").splitlines()]
        wrong += [f"no test said: {line}" for line in lines if line not in said]
        if drifted and tag.startswith("ship-type-stubs"):
            wrong.append("clean.pyi is not the stub that the build wrote")
        failed += bool(wrong)
        if not hasattr(os, "fork") and (CASES / tag / "hit_tests_fork.txt").exists():
            print(f"NOT RUN {tag}: its fork test, because this system has no fork")
        print(f"{'FAIL' if wrong else 'ok  '} {tag}: {named} reports named, {len(lines)} failing tests named")
        for w in wrong:
            print(f"       {w}")
    for row in (rows := unproved(shown)):
        print(f"FAIL controls.tsv: no case shows {row}")
    print(f"{len(tags) - failed} of {len(tags)} rules as their cases say")
    return 1 if failed or rows else 0


if __name__ == "__main__":
    try:
        code = main()
    except Broken as problem:
        print(f"UNCHECKED: {problem}", file=sys.stderr)
        code = 2
    sys.exit(code)
