+++
tag = "R:a-declaration-hides-its-commands-exit"
title = "`local x=$(cmd)` succeeds whatever `cmd` did: declare first, then assign"
error_class = "Declaring and assigning in one statement -- `local`, `export`, `readonly` or `declare` with a command substitution -- so the status is the declaration's, always 0, and the script goes on with an empty value; or putting `$(cmd)` inside another command's arguments, where its status is dropped"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "ShellCheck SC2155 and SC2312 (optional check); bash(1) 5.2, SIMPLE COMMAND EXPANSION -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "graduated", to = "lint:sg:declared-with-its-command", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: under `set -e`, `x=$(false)` stopped the script, while `local x=$(false)` and `export X=$(false)` did not."
+++

A plain assignment carries the status of its command substitution. Add `local` in front and the
status is that of `local`.

```bash
local dir=$(mktemp -d)       # mktemp fails, dir is empty, the script goes on
rm -rf "$dir/"*              # and this is now the root directory

local dir
dir=$(mktemp -d) || return   # the failure is seen
```

* **Two statements, always**, for `local`, `export`, `readonly`, `declare` and `typeset`. A constant
  (`local n=0`) is fine on one line.
* **Never put a command that can fail inside another command's arguments.** `echo "at $(git rev-parse
  HEAD)"` prints an empty string and exits 0. Assign it, check it, then print it.
* **An empty result is not an error either.** If the value must exist, say so on use with
  `"${dir:?}"` (`[R:a-destructive-path-is-proved-non-empty]`).

ShellCheck reports the first by default, but not for `declare -r x=$(cmd)` or `local -a x=($(cmd))`. The
second needs `enable=check-extra-masked-returns`.

Failure-mode check: **if this command printed nothing and failed, what would the variable hold?**
