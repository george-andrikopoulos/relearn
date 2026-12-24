# controls-pack: checks a project copies

Some rules can be held by something stronger than their text: a lint, a compiler flag, a type, a
test. Most of those belong in the project that holds the code, not here. This folder keeps them ready
to copy, one folder per language, each control beside the two cases that prove it.

```
controls-pack/<language>/
├── controls.tsv     which control holds which rule, and how much of it
├── <config files>   what a project copies: a lint table, compiler flags, a type, a test template
├── cases/<tag>/     hit.* holds the mistake; clean.* holds the correct form
├── run.sh           every case through the real tool
└── tools.txt        the versions the cases were run with
```

`rust` also holds tokio and unsafe Rust, `web` holds JavaScript, TypeScript and HTML, and `repository`
holds the rules about a whole checkout, in any language. `agent-tooling` is for programs that run an agent or
serve tools to one. `ebpf`, `kernel-module`, `low-latency` and
`rattle` run on Linux only.

## Install a control

1. Find the rule in `<language>/controls.tsv`. `config-file` names the file to copy.
2. Copy it into your project, or copy the lines under the rule's tag into the file you already have.
3. Run the tool in your own checks, so that a finding fails something.
4. See what is on and what is missing. This reads your configuration files, runs nothing and writes
   nothing:

   ```bash
   relearn installed --project <your project> --pack <this folder>
   ```

| It prints | Meaning |
|---|---|
| `ON` | Every package's `[lints]` table sets the lint to `warn` or higher. Cargo lints only. |
| `OFF` | A manifest sets the lint to `allow`. |
| `NAMED` | Another tool's file mentions the control. Read the line: `disable: [x]` mentions x too. |
| `COPIED` | The type or the test is there. Whether anything uses it was not read. |
| `DEFAULT` | The file here does not name it either: the tool reports it by default, if you run the tool. |
| `MISSING` | No file sets it, and the line says why. |

It exits 0 when every control is `ON`, 1 when any is `MISSING` or `OFF`, and 2 when the rest are
`NAMED`, `COPIED` or `DEFAULT`.

## What a control here proves

**It reports its hit case and accepts its clean case, on the machine that ran it.** It does not prove
that your project has it. relearn cannot see your project from the rule, so a rule that names one of
these controls says so in every instruction file:

> Held by lint:clippy::x where the controls pack is installed; elsewhere by this instruction alone.

The rule's text is always written out too, whatever its status.

**It does not prove that the control catches the mistake as people make it.** On 2026-12-23 the controls of the
first release ran on the code before real bug fixes that they had not seen:

| Pack | Mistakes caught | Not run, so counted as missed |
|---|---|---|
| `shell` | 29 of 46 | |
| `rust` | 95 of 200 | |
| `python` | 29 of 66 | |
| `go` | 43 of 100 | |
| `kernel-module` | 8 of 98 | |
| `sql`, `http-api`, `iam`, `shared-state` | 13 of 298 | types, compiler lints, black-box probes |
| `java`, `web` | 60 of 236 | bans, which reported 21 more; SpotBugs, jcstress, page tests |

The commits were chosen because a rule seemed to cover them, so this is no rate for bugs in general. Tests that run
the code did best and text patterns worst. The controls of `sql`, `http-api`, `iam`, `python`, `rust`, `go`, `java`,
`web`, `shared-state` and `kernel-module` were widened afterwards, so the table does not describe them. The wider Go analyzers caught 5 of 9 commits that they had
not seen, against 4 for the old ones. The new Python checks caught 21 of 33. The new patterns for secrets, files and agent tools caught 10 of 71.

**Some checks report a lot when you first switch them on.** `trait-open-or-sealed` asks for a decision on every public
trait (773 reports in 15 projects), `pyclass-without-pickle` on nearly every `#[pyclass]` (215 of 255 in 7), and
`raised-from-a-local` gave 75 reports in redis-py. Read the first reports before you let them fail a build.

`ast-grep scan` skips folders whose name begins with a dot. Give it `--no-ignore hidden`, or the patterns
for `.github/workflows` read nothing.

## Run the cases

```bash
bash scripts/controls-pack.sh              # every language
bash scripts/controls-pack.sh rust go      # these only
```

0: every control proved. 1: one was not. 2: a toolchain is not on this machine, so its cases did not
run. That is unchecked, not a pass. `scripts/check.sh` runs the folders that a push changes, with
`--changed origin/main`; run the whole pack by hand after an upgrade of a tool.

## Add a control

One row per rule and control in `<language>/controls.tsv`, tab separated, under this header:

```
tag	kind	control-id	config-file	covers	uncovered
```

- **`kind`** is `type`, `compiler`, `lint`, `property`, `test` or `detector`.
- **`control-id`** is the name the tool prints. Write an argument in brackets:
  `clippy::disallowed_methods[std::fs::rename]`. A trailing `(note)` is refused, because a rule's status
  would read it as a note.
- **`config-file`** is one path in the folder, or several with a comma or a space between them.
- **`covers`** is `WHOLE` only if the rule's error class cannot happen in code the tool sees. Otherwise it
  is `PART`, and `uncovered` says what a project with the control switched on can still get wrong. A `WHOLE`
  row leaves `uncovered` empty, or opens it with `outside the class:`.
- **`run.sh`** must exit 0, 1 or 2 as above, print a line for every tag, need no network, and leave the
  folder as it found it. A hit case counts only when the named control reports it.

A row is an offer. The rule changes when a person writes the control in its `status`:

| Row | Status |
|---|---|
| `PART` | `partial`, by `lint:<control-id>`, with the same gap in `uncovered` |
| `WHOLE`, in the rule's own language | `graduated`, to `lint:<control-id>` |
| `WHOLE`, and the rule's home is wider than the language | `partial`: the other languages are not covered |

A `property`, `test` or `detector` row is written `pack-property:`, `pack-test:` or `pack-detector:` in a
status, because `test:` there means a test in one repository. `relearn controls` fails when a row and a
status disagree, when a row names no rule, or when a case is missing.
