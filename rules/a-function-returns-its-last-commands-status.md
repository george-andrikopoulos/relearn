+++
tag = "R:a-function-returns-its-last-commands-status"
title = "A function's status is that of its last command: return the failure where it happens"
error_class = "Ending a function with an if, an echo or a cleanup line after the command that matters, so that a failure is reported as success, or ending it with a false test, so that a success stops the script"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits acme.sh 787b05ed, f5f2242d; nvm 0bcbb6f, a549731; pi-hole 1d61ab09, 2aa38f4f; bats-core 87380dc -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:function-ends-in-test-and + pack-test:test:fails-with-its-tool.sh", uncovered = "a function whose last line is an `if`, a cleanup or a message, on paths that the test does not run", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three shell projects had fixed it, and pi-hole a nearby case, in both directions. The statuses in the table were printed by bash 5.2."
+++

| The function ends with | Status | What it hides |
|---|---|---|
| `export_key; if [ -n "$v" ]; then echo ok; fi` | 0 | the export failed |
| `export_key; echo done` | 0 | the export failed |
| `export_key; [ -n "$v" ] && echo ok` | 1 | nothing: the export **worked** |

```bash
export_key() {
    openssl pkcs12 -export ... || return
    if [ -n "$verbose" ]; then echo "exported"; fi
}
```

* **Write `|| return` on the command that matters.** With no number it passes on the status it got.
* **Do not end a function with `[ ... ] && cmd`.** A false test becomes the function's status, and under
  `set -e` it stops the caller. Use `if`, which gives 0 when there was nothing to do.
* **Before a cleanup line, keep the status**: `cmd; rc=$?; rm -f "$tmp"; return "$rc"`.
* **Join steps with `&&`, not `;`**, also in a command sent through `ssh`. With `;` only the last step
  counts, and the later ones run on what the failed one left.
* **Print "done" only after the check.** acme.sh printed Success for an export that had failed.
* **Put single quotes round a trap that reads `$?`.** In double quotes it is read when the trap is set.
* **Test each function with its main command replaced by `false`.**

Failure-mode check: **if the important command here fails, which line turns that into the function's
status?**

`[R:a-declaration-hides-its-commands-exit]` and `[R:a-pipeline-reports-its-last-command]` lose the status on
one line. This loses it across lines.
