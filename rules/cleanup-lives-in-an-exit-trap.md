+++
tag = "R:cleanup-lives-in-an-exit-trap"
title = "Clean up in one `trap ... EXIT`, set as soon as there is something to clean"
error_class = "Removing temporary files or stopping a background process on the last lines of the script, which a failure, an `exit` or Ctrl-C never reaches -- or setting a second EXIT trap, which silently replaces the first"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, trap -- read, and the examples run on bash 5.2.21, 2026-12-21; extended from commits dokku 8d6a2d3a9; bats-core 87380dc, read 2026-12-23"
status = { kind = "partial", by = "lint:SC2064 + lint:sg:mktemp-without-trap + pack-test:test:leaves-nothing-behind.sh", uncovered = "a background process that nobody stops, and a trap that forgets one of two files", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: of two EXIT traps only the second ran; bash ran the trap when sent SIGTERM and dash did not; and the script's own exit status survived the trap."
+++

```bash
work=$(mktemp -d) || exit
trap 'rm -rf -- "${work:?}"' EXIT
```

* **Set it on the next line** after the thing exists. Single quotes, so the variable is read when the
  trap runs.
* **One trap per signal.** A second `trap ... EXIT` replaces the first, so a script with several things
  to clean calls one `cleanup` function and adds to that.
* **A function that sets a trap replaces its caller's.** Give it a subshell for a body,
  `helper() ( trap ... EXIT; ... )`, and both run. A Dokku helper had left a key file in `/tmp` on every
  call (8d6a2d3a9).
* **It runs on `exit`, on a `set -e` stop and, in bash, on Ctrl-C and SIGTERM.** Under dash a signal
  skips it, so an `sh` script also needs `trap 'exit 143' TERM` and `trap 'exit 130' INT`. Nothing
  runs on SIGKILL or a power cut, so the next start must cope with leftovers.
* **The script keeps its exit status**, unless the trap calls `exit` itself. Do not.
* **Kill what you started, by its id**: `kill "$pid"`, never by name, which also hits someone else's
  process. Then `wait` for it.
* **A subshell does not run its parent's trap**, and `exec` replaces the script, so the trap never runs.

Failure-mode check: **if line three fails, what is left behind?**
