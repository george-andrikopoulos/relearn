+++
tag = "R:an-unmatched-glob-is-its-own-text"
title = "A pattern that matches nothing is passed on as itself: decide what no files means"
error_class = "Looping over `*.log` or passing it to a command in a folder with no such file, so the loop runs once on a file literally named `*.log` -- or setting `nullglob` for the whole script, so `ls *.log` with no match becomes a bare `ls` and lists everything"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, Pathname Expansion, shopt nullglob and failglob -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "lint:sg:glob-loop-untested + pack-test:test:empty-folder.sh", uncovered = "a pattern passed straight to a command", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: a loop over `*.none` in an empty folder ran once with that text, and under nullglob `ls *.none` listed the whole folder."
+++

* **In a loop, test before use.** It is right in every shell and changes nothing else:

```bash
for f in ./*.log; do
    [ -e "$f" ] || continue
    ...
done
```

* **When files must exist, `shopt -s failglob`** makes an unmatched pattern an error and the command
  does not run. That is the right default for a check: no input is not a pass.
* **Set `nullglob` around the one line that needs it**, filling an array, and never for a script. With
  it, `ls *.log`, `cat *.log` and `grep x *.log` with no match lose their argument, and the last two
  wait on standard input.
* **Say what zero means.** A test runner that found no tests, or a gate that found no files, should fail
  or say so (`[R:a-loop-over-nothing-is-not-a-pass]`).
* **Write `./*.log`, not `*.log`**, so a name that starts with `-` cannot become an option
  (`[R:a-filename-can-be-anything]`).

Failure-mode check: **what does this line do in an empty folder?**
