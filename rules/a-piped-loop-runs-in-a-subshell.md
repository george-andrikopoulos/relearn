+++
tag = "R:a-piped-loop-runs-in-a-subshell"
title = "A loop at the end of a pipe runs in a subshell: its variables and its `exit` stay there"
error_class = "Writing `cmd | while read -r x; do ...; done` and using a count, a flag or an array it set after the loop -- or calling `exit` inside it to stop the script -- when the loop is another process and both vanish with it"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, Pipelines and shopt lastpipe; ShellCheck SC2030 and SC2031; Google Shell Style Guide, Pipes to While -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 5.2 and 3.2.57, dash 0.5.12, zsh 5.9.3 and busybox 1.36.1, 2026-12-23"
status = { kind = "partial", by = "lint:SC2030 + lint:SC2031 + lint:sg:exit-in-piped-loop", uncovered = "a value that another function or file reads after the loop", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: a counter incremented over two piped lines read 0 after the loop."
+++

In bash, dash and busybox each command in a pipeline runs in its own subshell. Nothing it sets comes back.
zsh runs the last one in the script itself, so there the variable survives and `exit` ends the script.

```bash
failed=0
list | while read -r f; do check "$f" || failed=1; done
exit "$failed"                                   # always 0

while read -r f; do check "$f" || failed=1; done < <(list)
exit "$failed"                                   # right, but list's own status is lost
```

* **Feed the loop by redirection**: from a file, `<<<"$out"`, or `< <(cmd)`. Capturing first keeps the
  producer's status too: `out=$(list) || exit`.
* **An empty here-string is still one line.** `<<<""` runs the loop once with an empty value, so skip
  it: `[ -n "$f" ] || continue`.
* **`exit` inside a piped loop ends the loop**, not the script. So does `return`.
* **A flag that guards a verdict is the dangerous case**: it fails towards green.

Failure-mode check: **is anything set inside this loop read after `done`?**
