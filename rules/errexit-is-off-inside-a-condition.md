+++
tag = "R:errexit-is-off-inside-a-condition"
title = "`set -e` is off inside anything whose status is tested, all the way down"
error_class = "Relying on `set -e` to stop a function at its first failure, then calling it as `if f`, `f && g` or `f || handler` -- which turns `set -e` off for every command inside it, so it runs on past the failure and returns the status of its last line"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, SHELL BUILTIN COMMANDS, set -e, and shopt inherit_errexit; ShellCheck SC2310 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 5.2 and 3.2.57, dash 0.5.12, zsh 5.9.3 and busybox 1.36.1, 2026-12-23"
status = { kind = "partial", by = "lint:SC2310 + lint:SC2311", uncovered = "a function of a file that ShellCheck cannot follow, and `set -e` that the caller switched on", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: under `set -e`, a function of `false; echo carried on` called as `f || echo handler` printed `carried on`, and the handler never ran. Adding error handling is what removed it."
+++

`set -e` is a backstop, not error handling. It is ignored in the test of an `if`, `while` or
`until`, before `&&` or `||`, after `!`, and in every command of a pipeline but the last. Inside a
function called there it is ignored for the **whole body**, and setting it again has no effect.

```bash
set -e
deploy() { build; upload; }
deploy || echo "failed"      # build fails, upload runs anyway
```

* **Handle a failure where it happens.** Write `build || return` inside the function; that works
  however the function is called.
* **To test a function, run it plainly and test its result afterwards**, or make it a script of its
  own: `if bash deploy.sh` runs under that script's own `set -e`.
* **In bash a command substitution does not inherit it.** `x=$(false; echo still ran)` runs on. Bash 4.4 and
  later stop there with `shopt -s inherit_errexit`. dash and zsh stop by themselves, and busybox `sh` runs on
  with no such option, so the same script behaves in two ways.
* **In a script that reports several failures, leave `set -e` off.** Record each status and exit
  non-zero at the end. Say so at the top of the file, so nobody adds it.

ShellCheck reports this only with `enable=check-set-e-suppressed`.

Failure-mode check: **is anything on the call path testing this function's status?**
