+++
tag = "R:the-shebang-names-the-shell-it-needs"
title = "A script that uses bash says so, is run as bash, and has Unix line endings"
error_class = "Writing `[[`, arrays, `local` or `pipefail` under `#!/bin/sh`, or starting a bash script with `sh script`, so on Debian and Ubuntu it runs under dash -- where `[[` is a missing command, which inside an `if` simply reads as false"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "ShellCheck SC3010, SC3040 and SC3043; Google Shell Style Guide, Which Shell to Use -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "lint:SC3010 + lint:SC1017 + lint:sg:sh-runs-a-script", uncovered = "a caller that is no shell script, such as `package.json` or cron", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced on Ubuntu 24.04: under dash, `if [[ a == a ]]` printed `not found` and took the else branch, `set -o pipefail` was refused, and a script with CRLF endings failed with a message about a missing file."
+++

* **`#!/usr/bin/env bash`** when the script uses anything bash adds. `#!/bin/sh` is a promise to use
  only POSIX, and ShellCheck then holds you to it.
* **`sh script` ignores the shebang.** Call it as `bash script` or run the file itself. Check the
  callers: `package.json`, `Makefile` (whose recipes use `/bin/sh`), Docker `RUN`, cron, CI steps.
* **A bashism inside a condition fails quietly.** The error goes to stderr and the test is just false.
* **Know which bash.** macOS ships 3.2, with no `mapfile`, no associative arrays and no
  `inherit_errexit`. Check `BASH_VERSINFO` at the top if you need more.
* **`grep`, `sed -i`, `date -d`, `readlink -f` and `stat` differ too**, between GNU, BSD and BusyBox. The
  shell is the smaller half of portability (`[R:a-tool-has-many-authors]`).
* **A CRLF in the first line asks for an interpreter that does not exist**, and the message names the
  script. Pin the endings (`[R:pin-eol-for-executable-text]`).

Failure-mode check: **which program will run this file on each machine it is meant for?**
