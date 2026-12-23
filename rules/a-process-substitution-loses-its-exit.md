+++
tag = "R:a-process-substitution-loses-its-exit"
title = "The command inside `<(...)` can fail and nothing sees it: capture it, or `wait` for it"
error_class = "Replacing a pipe with `done < <(cmd)` or `diff <(a) <(b)` and assuming `set -e` or `pipefail` now covers `cmd` -- when its status goes nowhere, so a failed producer is an empty input and the loop runs zero times and succeeds"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, Process Substitution; ShellCheck SC2312 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 3.2.57, zsh 5.9.3 and ShellCheck 0.11.0, 2026-12-23"
status = { kind = "graduated", to = "lint:sg:process-substitution-unread", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: under `set -eu` a loop fed by `<(false)` ran zero times and the script went on. `wait $!` straight after a loop fed by `<(exit 3)` gave 3."
+++

This is the other side of `[R:a-piped-loop-runs-in-a-subshell]`: the usual fix for the lost variable
loses the status.

* **If the output fits in memory, capture it first:**

```bash
out=$(find_targets) || exit
while read -r t; do ...; done <<<"$out"
```

* **If it does not, collect the status after the loop** (bash 4.4 and later):

```bash
while read -r t; do ...; done < <(find_targets)
wait $! || exit                  # find_targets' own status
```

  Before 4.4, and in zsh, that `wait` gives 127 even when all went well. ShellCheck reports the line with
  SC2312 all the same, so disable it there with the reason. It says nothing when `||` follows, as in
  `cat <(cmd) || true`.
  It must be the next command, since `$!` is only the most recent one. With two substitutions on a line,
  as in `diff <(a) <(b)`, write the first to a temporary file.
* **`diff <(a) <(b)` of two failures is `diff` of two empty inputs**, which is "no difference". A
  comparison used as a check needs both producers' statuses.
* **NUL bytes cannot be held in a variable**, so `find -print0` needs the second form.

Failure-mode check: **if this command printed nothing because it failed, how would the script know?**
