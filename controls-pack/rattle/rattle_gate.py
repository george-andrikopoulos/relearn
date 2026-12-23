#!/usr/bin/env python3
"""rattle_gate.py CHECK [ARGUMENT] FILE...   What Rattle accepts without a word, read from the text.

  clauses FILE.rt...            `≡ a - b` where b can exceed a, `≡ a / b` where b can be 0   [R:a-clause-is-antt-not-rust]
  patterns FILE.rt|.antt...     a name in a pattern that binds where it looks like a match
                                                                        [R:a-name-in-a-clause-pattern-binds]
  silent FILE.rt|.rs...         a public function that claims nothing        [R:proved-safe-is-not-proved-correct]
  roots FILE...                 a crate root without `#![never_panics]` or `#![total]`; code that expects
                                unwinding                                [R:a-rattle-panic-runs-no-destructor]
  obligations LIST FILE...      a type named in LIST that can be dropped     [R:a-value-is-linear-until-it-is-drop]
  build BUILD.bazel...          `proved = False`, `unproved`, a `.rs` root without an edition
                    [R:only-a-program-build-gives-a-verdict] [R:the-rust-dialect-is-not-rust]
  pin MODULE.bazel              Rattle by its full commit, from its own repository [R:rattle-is-a-research-preview]
  weaken BASE                   in a git checkout: what the crates claimed at BASE and no longer claim
                                                                   [R:a-proof-never-weakens-the-claim]

One finding a line, `file:line: check: what`. 0 none / 1 findings / 2 could not check.
A finding of `clauses`, `patterns`, `silent` or `roots` is answered by a comment on its line or the line above:
`// gate: why it is right`.
"""
import pathlib, re, subprocess, sys

FN = re.compile(r"\bfn\s+([A-Za-z_]\w*)")
CLAUSE = re.compile(r"\b(requires\*?|ensures\*?|\w+_only_if)(?:\s+\w+)?\s*\{")
WAIVER = "// gate: "


def blank(text):
    """The text with comments and string literals as spaces, so that offsets keep their lines."""
    keep = lambda m: re.sub(r"[^\n]", " ", m.group(0))
    return re.sub(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"', keep, text, flags=re.S)


def closing(text, at):
    """The offset after the brace that closes the one at `at`."""
    depth = 0
    for i in range(at, len(text)):
        depth += {"{": 1, "}": -1}.get(text[i], 0)
        if depth == 0:
            return i + 1
    raise ValueError(f"unclosed brace at offset {at}")


class Source:
    def __init__(self, path, text):
        self.path, self.text, self.code = path, text, blank(text)
        self.lines = text.split("\n")

    def line(self, at):
        return self.text.count("\n", 0, at) + 1

    def answered(self, n):
        return any(WAIVER in self.lines[i] for i in (n - 1, n - 2) if 0 <= i < len(self.lines))

    def clauses(self):
        for m in CLAUSE.finditer(self.code):
            end = closing(self.code, m.end() - 1)
            yield m.group(1), m.end(), self.code[m.end() : end - 1]

    def functions(self):
        """(name, offset, attributes and `pub` before it, clauses up to the body)."""
        for m in FN.finditer(self.code):
            i, clauses, depth = m.end(), [], 0
            while i < len(self.code):
                c = self.code[i]
                k = CLAUSE.match(self.code, i) if depth == 0 else None
                if k:
                    end = closing(self.code, k.end() - 1)
                    clauses.append((k.group(1), " ".join(self.code[k.end() : end - 1].split())))
                    i = end
                    continue
                depth += (c in "([") - (c in ")]")
                if depth == 0 and c in "{;":
                    break
                i += 1
            head = re.search(r"(?:#\[[^\n]*\]\s*|\b(?:pub(?:\([^)]*\))?|const|unsafe|async|safe)\s+)*$", self.code[: m.start()])
            yield m.group(1), m.start(), head.group(0), clauses


def clauses(src):
    """Only `≡ A - B` and `≡ A / B`, and only where no clause of the function bounds B. A wider pattern is mostly
    noise: ` - ` and ` / ` stand in 4 in 100 clauses of Rattle's own library, and rightly."""
    for _, at, _, found in src.functions():
        said = " ; ".join(t for _, t in found)
        for kind, text in found:
            if not kind.startswith("ensures"):
                continue
            for m in re.finditer(r"≡ ([\w.]+(?: [\w.]+)?) ([-/%]) ([A-Za-z_][\w.]*)(?=$| [×⊎;)])", text):
                a, op, b = m.groups()
                bound = rf"\b{re.escape(b)} [≤<] {re.escape(a)}\b|\b{re.escape(a)} [≥>] {re.escape(b)}\b" if op == "-" else rf"0 < {re.escape(b)}\b|\b{re.escape(b)} (?:≢|> ) ?0|\b{re.escape(b)} ≢ 0"
                if not re.search(bound, said):
                    why = f"where `{a} < {b}` it is 0" if op == "-" else f"AnTT gives it a value where `{b}` is 0"
                    yield at, f"`{a} {op} {b}`: {why}, and no clause excludes that"


def patterns(src):
    parts = [(0, src.code)] if src.path.endswith(".antt") else [(at, t) for _, at, t in src.clauses()]
    for start, text in parts:
        for m in re.finditer(r"[\[|]([^\[\]|↦;]*)↦", text):
            for t in re.finditer(r"\S+", m.group(1)):
                w = t.group(0).strip("(),")
                if w.startswith("types."):
                    continue
                if re.fullmatch(r"[A-Z][A-Z0-9_]+", w) or re.fullmatch(r"-?\d+[iu](\d+|size)|-\d+", w) or "'" in w or "::" in w or re.search(r"\w[+*/<=-]+\w", w):
                    yield start + m.start(1) + t.start(), f"`{w}` in a pattern is a new variable that matches everything; compare with ≡"


def silent(src):
    for name, at, head, found in src.functions():
        if re.search(r"\bpub\s", head) and not any(k.startswith("ensures") for k, _ in found):
            yield at, f"`{name}` is proved safe and claims no result"


def roots(src):
    if pathlib.PurePath(src.path).stem in ("lib", "main") and not re.search(r"#!\[(never_panics|total)\]", src.code):
        yield 0, "the crate root does not say `#![never_panics]`: one panic ends the process with no destructor run"
    for m in re.finditer(r"\b(catch_unwind|resume_unwind|AssertUnwindSafe|UnwindSafe)\b", src.code):
        yield m.start(), f"`{m.group(1)}`: nothing unwinds"


def obligations(src, names):
    for n in names:
        drop = rf"#\[derive\([^\]]*\b(?:Drop|Copy)\b[^\]]*\)\]\s*(?:#\[[^\n]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum)\s+{n}\b|\bimpl\b[^{{;]*\bDrop\s+for\s+{n}\b"
        for m in re.finditer(drop, src.code):
            yield m.start(), f"`{n}` is an obligation, and this lets it be forgotten"


def build(src):
    code = re.sub(r"#[^\n]*", lambda m: " " * len(m.group(0)), src.text)
    for m in re.finditer(r"\bproved\s*=\s*False\b|\bunproved(?:_\w+)?\s*=\s*\[\s*[^\]\s]|--unproved\b", code):
        yield m.start(), f"`{m.group(0).split('=')[0].strip()}`: a green build of this proves nothing"
    for m in re.finditer(r"\brattle_(?:library|binary)\(", code):
        depth, end = 1, m.end()
        while end < len(code) and depth:
            depth += {"(": 1, ")": -1}.get(code[end], 0)
            end += 1
        here = pathlib.Path(src.path).parent / "src"
        if any((here / r).exists() for r in ("lib.rs", "main.rs")) and "crate_edition" not in code[m.end() : end]:
            yield m.start(), "a `.rs` root without `crate_edition`: it gets 2024's rules, whatever Cargo.toml says"


def pin(src):
    code = re.sub(r"#[^\n]*", lambda m: " " * len(m.group(0)), src.text)
    named = [m for m in re.finditer(r"\b(\w+)_override\((.*?)\)", code, re.S) if re.search(r'module_name\s*=\s*"rattle"', m.group(2))]
    if not named:
        yield 0, "nothing says which Rattle this is"
    for m in named:
        if m.group(1) != "git":
            yield m.start(), f"`{m.group(1)}_override` names no commit"
        elif not re.search(r'commit\s*=\s*"[0-9a-f]{40}"', m.group(2)):
            yield m.start(), "no full 40-digit commit"
        elif not re.search(r'remote\s*=\s*"(?:https://|git@)github\.com[/:]anthropics/rattle(?:\.git)?"', m.group(2)):
            yield m.start(), "not anthropics/rattle: a fork is another, unvetted project"


MARKS = {"lost": ("total", "never_panics"), "gained": ("partial", "unconfined")}


def claims(files):
    """What a set of files claims: {(file, function, nth): (attributes, clauses)}, and the texts read whole."""
    fns, whole = {}, {}
    for path, text in files.items():
        if path.endswith((".rt", ".rs")):
            s, seen = Source(path, text), {}
            for name, at, head, found in s.functions():
                seen[name] = seen.get(name, 0) + 1
                fns[path, name, seen[name]] = (head, found, s.line(at))
            whole[path] = set(re.findall(r"#!\[(?:total|never_panics)\]", s.code))
        elif "/specs/" in "/" + path or "/lemmas/" in "/" + path:
            whole[path] = " ".join(text.split())
    return fns, whole


def weaken(base):
    git = lambda *a: subprocess.run(["git", *a], check=True, capture_output=True, text=True, encoding="utf-8").stdout
    if "\nContract-change: " in git("log", "-1", "--format=\n%B"):
        print("weaken: the last commit says `Contract-change:`; its author answers for the claims")
        return
    wanted = lambda p: p.endswith((".rt", ".rs", ".antt")) or p.endswith(("BUILD.bazel", "/BUILD"))
    was = {p: git("show", f"{base}:{p}") for p in git("ls-tree", "-r", "--name-only", base).split("\n") if wanted(p)}
    now = {str(p): p.read_text(encoding="utf-8") for p in map(pathlib.Path, git("ls-files", "-co", "--exclude-standard").split("\n")) if wanted(p.as_posix()) and p.is_file()}
    (old, old_whole), (new, new_whole) = claims(was), claims(now)
    for key, (head, found, _) in old.items():
        path, name, _ = key
        if key not in new:
            if found:
                yield f"{path}:1", f"`{name}` and its contract are gone"
            continue
        head2, found2, line = new[key]
        where = f"{path}:{line}"
        for k, text in found:
            if not k.startswith("requires") and (k, text) not in found2:
                yield where, f"`{name}` no longer claims `{k} {{ {text} }}`"
        for k, text in found2:
            if k.startswith("requires") and (k, text) not in found:
                yield where, f"`{name}` now asks its callers for `{text}`"
        for m in MARKS["lost"]:
            if f"#[{m}]" in head and f"#[{m}]" not in head2:
                yield where, f"`{name}` lost `#[{m}]`"
        for m in MARKS["gained"]:
            if f"#[{m}" in head2 and f"#[{m}" not in head:
                yield where, f"`{name}` gained `#[{m}]`"
    for path, had in old_whole.items():
        if isinstance(had, str):
            if new_whole.get(path) != had:
                yield f"{path}:1", "a definition that contracts use has changed"
        else:
            for mark in sorted(had - new_whole.get(path, set())):
                yield f"{path}:1", f"the crate lost `{mark}`"
    loose = re.compile(r"proved\s*=\s*False|unproved\w*\s*=\s*\[[^\]]+\]|axioms\s*=\s*\[[^\]]+\]")
    for path in (p for p in now if p.endswith(("BUILD.bazel", "BUILD"))):
        for text in sorted(set(loose.findall(now[path])) - set(loose.findall(was.get(path, "")))):
            yield f"{path}:1", f"the build gained `{' '.join(text.split())}`"


def main(argv):
    if len(argv) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    check, rest, extra, n = argv[0], argv[1:], [], 0
    if check == "weaken":
        for where, what in weaken(rest[0]):
            n += 1
            print(f"{where}: weaken: {what}")
        return 1 if n else 0
    if check == "obligations":
        extra = [[w for w in pathlib.Path(rest[0]).read_text(encoding="utf-8").split("\n") if w and not w.startswith("#")]]
        rest = rest[1:]
        if not extra[0]:
            raise ValueError("the list of obligations is empty")
    run = {"clauses": clauses, "patterns": patterns, "silent": silent, "roots": roots, "obligations": obligations, "build": build, "pin": pin}[check]
    if not rest:
        raise ValueError("no file to read")
    for path in rest:
        src = Source(path, pathlib.Path(path).read_text(encoding="utf-8"))
        for at, what in run(src, *extra):
            line = src.line(at)
            if check in ("clauses", "patterns", "silent", "roots") and src.answered(line):
                continue
            n += 1
            print(f"{path}:{line}: {check}: {what}")
    return 1 if n else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        sys.exit(main(sys.argv[1:]))
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as e:
        print(f"rattle_gate: could not check: {type(e).__name__}: {e}", file=sys.stderr)
        sys.exit(2)
