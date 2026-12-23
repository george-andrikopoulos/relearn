+++
tag = "R:a-pipeline-reports-its-last-command"
title = "A pipeline's status is its last command's, and `pipefail` has a trap of its own"
error_class = "Reading the status of `build | tee log` or `producer | filter` as the producer's, so a failure upstream passes -- or switching on `pipefail` and then trusting `producer | grep -q x`, where grep's early exit kills the producer and a match is reported as no match"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "bash(1) 5.2, Pipelines and SIGPIPE; ShellCheck SC2312 -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on zsh 5.9.3, 2026-12-23"
status = { kind = "partial", by = "lint:SC2312 + lint:sg:early-reader-under-pipefail", uncovered = "a pipeline under `pipefail` whose status nobody reads", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Both halves were reproduced: `false | tail -1` exits 0, and with pipefail on, `seq 1 1000000 | grep -q 1` took the not-found branch with statuses 141 and 0."
+++

`a | b` exits with the status of `b`. The global rule about checks is
`[R:verdict-survives-the-channel]`; this is how to write the pipeline.

* **Put `set -o pipefail` at the top of a bash script.** The status becomes that of the rightmost
  command that failed. It is off by default, and older `sh` implementations refuse it
  (`[R:the-shebang-names-the-shell-it-needs]`).
* **With `pipefail`, never end a pipeline in a command that stops reading early.** `grep -q`,
  `head` and `sed q` exit at their answer, the producer is killed by SIGPIPE, and the pipeline
  reports 141. It depends on how much was still to be written, so it passes on a small input.

```bash
if producer | grep -q x; then ...          # a match can take the else branch
out=$(producer) || exit                    # the producer's own status
if grep -q x <<<"$out"; then ...           # and then the question
```

* **When each stage matters, read `PIPESTATUS`** on the very next line, copied whole:
  `st=("${PIPESTATUS[@]}")`. Any command in between replaces it. In zsh
  that name is empty: the array is `pipestatus`.
* **Do not answer 141 with `|| true`.** That hides the producer's real failures as well.

Failure-mode check: **if the first command of this pipeline failed, which line would notice?**
