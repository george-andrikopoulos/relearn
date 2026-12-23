+++
tag = "R:subprocess-run-checks-its-exit"
title = "A subprocess is run from an argument list, and its exit status is checked"
error_class = "Calling `subprocess.run`, `call` or `Popen` without `check=True` or an explicit returncode test, so a failed command returns normally and the program proceeds on missing output -- or building the command as one string with `shell=True`, so a filename with a space splits into two arguments and one with a quote or semicolon runs as shell syntax"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits poetry e92de61e -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:ruff:TID251[subprocess] + lint:typed:raw-child + type:lib.child.run", uncovered = "a child process that a library starts", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. The global layer already carries a rule about a verdict lost between a check and the decision; `subprocess.run` loses it by default, because a failure is reported by returning normally. That makes it a language rule, not only an instance of the global one: the safe call is the longer one."
+++

`subprocess.run` reports a failure by **returning**. Without `check=True` a non-zero exit
status is a field on the result that nobody reads, and the program carries on with empty
output as if the command had succeeded — the verdict lost in transit that
`[R:verdict-survives-the-channel]` describes, built into the standard library's default.

```python
subprocess.run(["git", "push"])                 # a failed push is ignored
subprocess.run(["git", "push"], check=True)     # raises CalledProcessError
out = subprocess.run(cmd, check=True, capture_output=True,
                     text=True, encoding="utf-8").stdout
```

* **`check=True` on every call**, or an explicit `returncode` test on the very next line when a
  non-zero status is an expected answer — `grep` exits 1 for "no match". The exception carries
  the command, the status and, when captured, the output; handle it where the program knows
  what the failure means (`[R:catch-only-what-you-can-handle]`).
* **Pass a list, not a string, and no `shell=True`.** With a list, each element is one
  argument and nothing is interpreted. A string with `shell=True` hands the line to a shell,
  so a path containing a space becomes two arguments and one containing `;` or `$(...)`
  executes. When a pipeline is genuinely needed, connect the processes in Python, or quote
  with `shlex.quote` — knowing that it quotes for POSIX shells and not for `cmd.exe`.
* **Set a `timeout`** on anything that can hang — a network command, a tool waiting for input
  that will never come — and pass `stdin=subprocess.DEVNULL` to a child that should not read.
  The timeout kills one process: what a shell had started runs on
  (`[R:a-stopped-command-takes-its-children]`).
* **Name the interpreter deliberately.** Run Python with `sys.executable`, never `"python"`,
  which is whichever interpreter `PATH` finds first; for any other tool, `shutil.which` makes
  the resolution explicit and testable.

ruff's `PLW1510` (`subprocess.run` without `check`) and `S602`, `S604`, `S605` (a shell, `os.system`
included) hold the mechanical half. `PLW1510` looks at `run` only: a `subprocess.call` or a `Popen.wait()`
whose status nobody reads passes. Use `run` or `check_call`. `S603` reports every call whose arguments
are not literals, so it marks a place to read, not a mistake.

Failure-mode check, for every external command: **if this exits non-zero, which line notices —
and what does a filename with a space do to it?**
