+++
tag = "R:a-destructive-path-is-proved-non-empty"
title = "Before `rm -rf` under a variable, prove the variable is not empty"
error_class = "Building the target of a delete, a move or a recursive chown from a variable that can be empty, so `rm -rf $dir/*` becomes `rm -rf /*` -- and trusting `set -u` to stop it, which catches an unset variable and not an empty one"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "ShellCheck SC2115; bash(1) 5.2, Parameter Expansion -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "lint:SC2115 + lint:sg:destructive-path-unproved", uncovered = "a path put together earlier in a variable, and `git clean`, `mv` or `rsync --delete`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced with echo in front: an empty d turned `$d/*` into /bin, /boot, /dev and the rest. Under `set -u` an empty value passed."
+++

* **`"${dir:?}"` on the line that deletes.** It stops the script when the variable is unset **or**
  empty. `set -u` only sees unset, and a failed `$(...)` gives you empty
  (`[R:a-declaration-hides-its-commands-exit]`).

```bash
rm -rf "$dir/"*              # empty dir: everything under /
rm -rf -- "${dir:?}/"*       # empty dir: the script stops
```

* **Delete only what you made.** Create it with `mktemp -d`, keep that one variable, and remove it in
  the exit trap (`[R:cleanup-lives-in-an-exit-trap]`). Do not rebuild the path from its parts.
* **For a path that came from outside**, check that it is where you expect: resolve it with
  `realpath` and compare the prefix, slash included, before touching it.
* **Print the target first** when a person is running it, and offer a dry run.

Failure-mode check: **what is the largest thing this line deletes if one variable is empty?**
