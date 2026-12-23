+++
tag = "R:shell-stays-small-and-checked"
title = "Shell is for short glue: ShellCheck every script, and rewrite one that has grown logic"
error_class = "Letting a wrapper script gather parsing, data structures and error recovery until nobody can say what it does on failure -- or committing any script without ShellCheck, which finds most of these mistakes in a second"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "Google Shell Style Guide, When to use Shell; ShellCheck 0.9.0, run over one bad example of each rule in this set -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run of ShellCheck 0.11.0, 2026-12-23"
status = { kind = "partial", by = "lint:sg:disable-without-a-reason + pack-test:test:check-shell-in-a-repo.sh", uncovered = "whether a script holds logic that belongs in a program", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. By default ShellCheck 0.9.0 flagged the bad line of about half the rules here. With two optional checks on it also saw a lost process substitution and a set -e switched off by its caller. It said nothing about eval, an unmatched glob, or an unchecked cd once the script had `set -e`."
+++

* **Run `shellcheck` on every script, in the same gate as the other linters.** Turn on the two optional
  checks that matter, in `.shellcheckrc`:

```
enable=check-set-e-suppressed
enable=check-extra-masked-returns
```

* **Never write `shell=bash` in `.shellcheckrc`.** It is believed before the first line of the script, so a
  bashism in a `#!/bin/sh` file is no longer reported.
* **Suppress one line at a time, with a reason**: `# shellcheck disable=SC2086 # split on purpose`.
* **A clean run is not a correct script.** It does not see `eval`, a missing tool, an empty folder, a
  loop that ran zero times, or `pipefail` turning a `grep -q` match into a failure.
* **Google's limit is 100 lines, or any control flow that is not straightforward.** Past that, rewrite now,
  while it is short. Sooner if it needs nested data, JSON beyond one `jq` call, fractions, parallel jobs
  with results, or recovery halfway through.
* **Start every bash script the same way**: the shebang, `set -uo pipefail`, and either `set -e` or a line
  saying why not (`[R:errexit-is-off-inside-a-condition]`).
* **Put the body in `main` and call it on the last line** with `main "$@"; exit`, so an edit to the file
  during a long run cannot change what runs next.

Failure-mode check: **could a colleague say what this script does if its fifth command fails?**
