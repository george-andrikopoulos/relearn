+++
tag = "R:a-failed-cd-stops-the-script"
title = "A `cd` that fails leaves the script in the old folder: check it on the same line"
error_class = "Changing directory without checking it, so when the folder is missing or misnamed every relative command after it -- the delete, the extract, the commit -- runs somewhere else"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "ShellCheck SC2164 -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "lint:SC2164 + lint:sg:cd-unchecked", uncovered = "a `cd` in a sourced file, and a `CDPATH` that leads elsewhere", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: after a `cd` to a missing folder the script printed an error and carried on in the folder it started in."
+++

* **`cd "$dir" || exit`** in a script, `|| return` in a function. Do it under `set -e` too: a caller
  can have switched that off (`[R:errexit-is-off-inside-a-condition]`), and ShellCheck stops reporting
  an unchecked `cd` as soon as the file says `set -e`.
* **Do it in a subshell when the change is temporary**, so there is no way back to get wrong:

```bash
( cd "$dir" && make )       # the script itself never moved
```

* **Prefer not to move at all.** `git -C "$dir"`, `make -C`, `tar -C` and a full path say on the line
  itself where the work happens.
* **A script that reads its own neighbours starts from its own folder**, not from wherever it was
  called: `cd "$(dirname "$0")/.." || exit 2`.
* **Unset `CDPATH`, or write `cd ./name`,** in a script that others run: with it set, `cd name` can go
  to another tree and print the path into a `$(...)`.

Failure-mode check: **if this folder did not exist, what would the next line touch?**
