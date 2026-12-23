+++
tag = "R:a-loop-over-nothing-is-not-a-pass"
title = "A script that checks things fails when it found nothing to check, or a tool it needs is missing"
error_class = "Writing a check as a loop over files, tests or hosts and exiting 0 at the end, so a wrong path, a renamed folder or a missing tool gives zero iterations and a green result"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "relearn scripts/check.sh, which exits 2 for a missing jq; bash(1) 5.2, Shell Function Definitions and exit -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "pack-test:test:empty-folder.sh", uncovered = "a script that nobody runs in an empty folder, and a tool that is missing", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Every other rule in this set ends here: an unmatched pattern, a failed producer and a swallowed list all leave a loop that ran too few times and a status of 0."
+++

* **Count, print the count, and refuse zero:**

```bash
checked=0; failed=0
for f in ./tests/*.sh; do
    [ -e "$f" ] || continue
    bash "$f" || failed=$((failed+1))
    checked=$((checked+1))
done
echo "checked $checked, failed $failed"
[ "$checked" -gt 0 ] || { echo "nothing was checked" >&2; exit 2; }
[ "$failed" -eq 0 ]
```

* **Check for the tools at the top**: `command -v jq >/dev/null || { echo "jq is missing" >&2; exit 2; }`.
  Status 127 in the middle of a pipeline is easy to lose.
* **Keep "could not check" apart from "failed".** One status for each, both non-zero.
* **Return the count of failures as 0 or 1, never as the status.** A status is one byte, so 256 failures
  exit 0.
* **Prove it can fail** by feeding it one known-bad input, once, on every run or in its own test
  (`[R:evidence-must-discriminate]`).

Failure-mode check: **if every path in this script were wrong, what would it exit with?**
