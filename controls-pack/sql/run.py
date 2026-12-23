"""Runs every case of the SQL pack. Needs sqlfluff with the plugin, squawk, psycopg, cargo, and a PostgreSQL 18 or
later: PG_BIN names the folder with initdb, pg_ctl and postgres. A server is made in a temporary folder and removed.

A case says in its first lines what must happen:
  *.sg-ID.EXT      ast-grep must report ID and nothing else; clean.sg-ID.EXT nothing at all
  *.sql            `expect: CODE ...` for sqlfluff (dialect postgres, or `sqlfluff:dialect:sqlite`)
  *.squawk.sql     `expect: rule ...` for squawk
  *.sqlite.sql, *.postgres.sql   `finds: finding, ...` for tests/schema-checks.*.sql
  *.py             case(pg): a hit must raise db_laws.LawBroken, a clean one must return
  *.rs             `expect: E0000 or a lint` for cargo clippy; a clean one must compile
Exit 0: all as named. 1: a disagreement. 2: something is missing.
"""
import collections
import importlib.util
import json
import os
import pathlib
import re
import shutil
import socket
import sqlite3
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "tests"))


def missing(what: str) -> None:
    print(f"UNCHECKED {what} is missing", file=sys.stderr)
    raise SystemExit(2)


def tool(name: str) -> str:
    beside = pathlib.Path(sys.executable).parent
    return shutil.which(name, path=str(beside)) or shutil.which(name) or missing(name)


try:
    import psycopg

    import db_laws
except ImportError as e:
    missing(e.name)
SQLFLUFF, SQUAWK, CARGO = tool("sqlfluff"), tool("squawk"), tool("cargo")
PG_BIN = os.environ.get("PG_BIN") or missing("PG_BIN, the folder of initdb and postgres,")
if "relearn.not_in_select" not in subprocess.run([SQLFLUFF, "rules"], capture_output=True, text=True, cwd=HERE).stdout:
    missing("the sqlfluff plugin (pip install ./sqlfluff-relearn)")

bad: list[str] = []
seen: dict[str, set[str]] = collections.defaultdict(set)
CASES = sorted(p for p in (HERE / "cases").glob("*/*") if p.is_file())
if not CASES:
    missing("every case")


def named(path: pathlib.Path, key: str) -> list[str]:
    m = re.search(rf"^(?:--|//|#) {key}: (.*)$", path.read_text(encoding="utf8"), re.M)
    if m is None:
        return []
    return [x.strip() for x in (m[1].split(",") if key == "finds" else m[1].split())]


def judge(path: pathlib.Path, found: set[str], wanted: list[str], detail: str = "") -> None:
    tag, hit = path.parent.name, path.name.startswith("hit")
    if hit and not wanted:
        bad.append(f"{tag}/{path.name}: names nothing")
    elif hit and (quiet := set(wanted) - found):
        bad.append(f"{tag}/{path.name}: silent: {sorted(quiet)}; reported: {sorted(found)} {detail}")
    elif not hit and found:
        bad.append(f"{tag}/{path.name}: reported {sorted(found)} {detail}")
    if hit:
        seen[tag] |= found & set(wanted)


def kind(suffix: str) -> list[pathlib.Path]:
    every = [p for p in CASES if p.name.endswith(suffix) and ".sg-" not in p.name]
    return every if suffix != ".sql" else [p for p in every if len(p.suffixes) == 1]


def ast_grep() -> None:
    tool_ = os.environ.get("AST_GREP") or shutil.which("ast-grep") or missing("ast-grep (AST_GREP)")
    out = subprocess.run([tool_, "scan", "-c", "sgconfig.yml", "--json=compact", "cases"], capture_output=True, text=True, encoding="utf8", cwd=HERE)
    try:
        hits = json.loads(out.stdout)
    except ValueError:
        missing(f"an answer of ast-grep: {out.stderr[:300]}")
    found = collections.defaultdict(set)
    for h in hits:
        found[(HERE / h["file"]).resolve()].add(h["ruleId"])
    for p in (p for p in CASES if ".sg-" in p.name):
        wanted = re.search(r"\.sg-([a-z-]+)\d*\.", p.name)[1]
        got = found[p.resolve()]
        if p.name.startswith("hit") and got - {wanted}:
            bad.append(f"{p.parent.name}/{p.name}: also reported {sorted(got - {wanted})}")
        judge(p, got, [wanted])


def sqlfluff() -> None:
    for dialect in ("postgres", "sqlite"):
        files = [p for p in kind(".sql") if ("dialect:sqlite" in p.read_text(encoding="utf8")) == (dialect == "sqlite")]
        out = subprocess.run([SQLFLUFF, "lint", "--dialect", dialect, "--format", "json", *map(str, files)], capture_output=True, text=True, cwd=HERE)
        found = {pathlib.Path(f["filepath"]).resolve(): {v["code"] for v in f["violations"]} for f in json.loads(out.stdout[out.stdout.index("["):])}
        for p in files:
            judge(p, found[p.resolve()], named(p, "expect"))


def squawk() -> None:
    for p in kind(".squawk.sql"):
        out = subprocess.run([SQUAWK, "--config", ".squawk.toml", "--reporter", "json", str(p)], capture_output=True, text=True, cwd=HERE)
        judge(p, {v["rule_name"] for v in json.loads(out.stdout or "[]")}, named(p, "expect"))


def schemas(pg: str) -> None:
    for p in kind(".sqlite.sql"):
        c = sqlite3.connect(":memory:")
        c.executescript(p.read_text(encoding="utf8"))
        found = c.execute((HERE / "tests/schema-checks.sqlite.sql").read_text(encoding="utf8")).fetchall()
        judge(p, {f[0] for f in found}, named(p, "finds"), str(found))
    for p in kind(".postgres.sql"):
        with psycopg.connect(pg, autocommit=True) as c:
            c.execute("DROP SCHEMA public CASCADE")
            c.execute("CREATE SCHEMA public")
            c.execute(p.read_text(encoding="utf8"))
            found = c.execute((HERE / "tests/schema-checks.postgres.sql").read_text(encoding="utf8")).fetchall()
        judge(p, {f[0] for f in found}, named(p, "finds"), str(found))


def laws(pg: str) -> None:
    for p in kind(".py"):
        spec = importlib.util.spec_from_file_location(f"case_{p.stem}", p)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        law = " ".join(re.findall(r"laws\.(\w+)\(", p.read_text(encoding="utf8")))
        try:
            module.case(lambda: psycopg.connect(pg, autocommit=True))
            judge(p, set(), [law])
        except db_laws.LawBroken as e:
            judge(p, {law}, [law], str(e))
        except Exception as e:  # noqa: BLE001  the wrong reason
            bad.append(f"{p.parent.name}/{p.name}: {type(e).__name__}: {e}")


def rust() -> None:
    crate = HERE / "rust"
    base = [CARGO, "--offline"]
    env = {**os.environ, "CARGO_TARGET_DIR": os.environ.get("CARGO_TARGET_DIR", str(crate / "target"))}
    with tempfile.TemporaryDirectory() as d:
        work = pathlib.Path(d)
        for f in ("Cargo.toml", "Cargo.lock", "clippy.toml"):
            shutil.copy(crate / f, work)
        for f in ("src", "tests"):
            shutil.copytree(crate / f, work / f)
        (work / "examples").mkdir()
        names = {}
        for p in kind(".rs"):
            names[re.sub(r"\W", "_", f"{p.parent.name}_{p.stem}")] = p
            shutil.copy(p, work / "examples" / (re.sub(r"\W", "_", f"{p.parent.name}_{p.stem}") + ".rs"))
        found: dict[str, set[str]] = {n: set() for n in names}
        out = subprocess.run([*base, "clippy", "-j4", "--examples", "--keep-going", "--message-format", "json"], capture_output=True, text=True, encoding="utf8", cwd=work, env=env)
        built = False
        for line in out.stdout.splitlines():
            m = json.loads(line)
            built |= m["reason"] == "compiler-artifact" and m["target"]["name"] == "sql_controls"
            if m["reason"] == "compiler-message" and m["message"]["level"] == "error" and m["message"]["code"]:
                found.setdefault(m["target"]["name"], set()).add(m["message"]["code"]["code"])
        if not built:
            print(out.stderr, file=sys.stderr)
            missing("a crate from Cargo.lock (cargo fetch), or the library does not build: it")
        for n, p in names.items():
            judge(p, found[n], named(p, "expect"))
        ran = subprocess.run([*base, "test", "-j4", "--test", "laws"], capture_output=True, text=True, encoding="utf8", cwd=work, env=env)
        m = re.search(r"test result: ok\. (\d+) passed", ran.stdout)
        if ran.returncode or not m:
            bad.append("rust/tests/laws.rs: " + (ran.stdout + ran.stderr)[-1500:])
        else:
            print(f"rust/tests/laws.rs: {m[1]} laws hold")
            seen["rust"] |= set(re.findall(r"^test (\w+)", ran.stdout, re.M))


with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
    data = pathlib.Path(d) / "pg"
    exe = {n: shutil.which(n, path=PG_BIN) or missing(n) for n in ("initdb", "pg_ctl")}
    env = {**os.environ, "LC_ALL": "C"}
    subprocess.run([exe["initdb"], "-D", str(data), "-U", "pg", "-A", "trust", "-E", "UTF8", "--no-locale", "-N"], check=True, capture_output=True, env=env)
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    subprocess.run([exe["pg_ctl"], "-D", str(data), "-w", "-l", str(pathlib.Path(d) / "log"), "-o", f"-p {port} -c listen_addresses=127.0.0.1 -c deadlock_timeout=200ms", "start"],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
    try:
        url = f"host=127.0.0.1 port={port} user=pg dbname=postgres"
        schemas(url)
        laws(url)
    finally:
        subprocess.run([exe["pg_ctl"], "-D", str(data), "-m", "immediate", "-w", "stop"], check=False, stdout=subprocess.DEVNULL, env=env)
sqlfluff()
squawk()
ast_grep()
rust()

controls = [line.split("\t") for line in (HERE / "controls.tsv").read_text(encoding="utf8").splitlines()[1:]]
for tag, _, ids, *_ in controls:
    for i in ids.split():
        name = i.split(":", 1)[-1].replace("_", " ") if i.startswith("schema:") else i.removeprefix("law:").removeprefix("rust:")
        if name not in seen[tag] | seen["rust"]:
            bad.append(f"controls.tsv: {tag}: {i} was never seen to report")
tags = {p.parent.name for p in CASES}
for tag in sorted(tags):
    files = [p.name for p in CASES if p.parent.name == tag]
    if not any(f.startswith("hit") for f in files) or not any(f.startswith("clean") for f in files):
        bad.append(f"{tag}: needs a hit and a clean")
    print(f"{'FAIL' if any(tag in b for b in bad) else 'ok  '} {tag} ({len(files)} cases)")
for b in bad:
    print("  " + b)
print(f"{len(tags)} tags, {len(CASES)} cases, {len(controls)} controls: {'FAIL' if bad else 'PASS'}")
raise SystemExit(bool(bad))
