+++
tag = "R:add-only-what-was-asked"
title = "Add only what the request or a loaded rule requires"
error_class = "Adding work nobody asked for because it looks like good practice, so the reviewer must separate it from the fix and it ships undecided"
home = { kind = "global" }
created = "2026-12-07"
origin = "codified"
source = "Don't Over-Engineer It: AI Coding Agents Write Too Much Code, and a Short Prompt Reduces It, arXiv:2612.04613 (v1 2026-12-02), https://arxiv.org/abs/2612.04613 -- abstract read 2026-12-07"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-07 from arXiv:2612.04613, abstract read that day. Over 6,790 agent-task pairs from 14 public agents on SWE-bench Verified, the median patch ran from 0.67x to 8.20x the size of the reference fix depending on the agent. Patches within 1-1.5x of the reference resolved 59.6% of tasks against 34.8% above 10x, under difficulty controls. A short system-prompt constraint against unrequested tests, docs, type annotations, error handling and refactors cut the mean over-engineering score by 40% across 14 models from 7 providers, mostly by stopping edits to files the reference fix does not touch, with no significant change in aggregate resolution. Excluding test files the reduction was 14%. This is Paper 3's invented requirement measured with the denominator Paper 3 lacked: commit size is skedasis's numerator, and this paper divides by the reference."
published_incident = "Codified from a published measurement of coding agents' patches against reference fixes, not mined from a failure. Across fourteen agents the median patch ran from under the reference's size to eight times it, oversized patches resolved fewer tasks, and one short instruction to make the minimal change cut the excess by two fifths without lowering the solve rate. Most of the cut came from files the reference fix never touched. What made it a rule rather than a style preference is that the excess was measured against what the task needed, not against a taste for small diffs."

[probe]
task = "bin/slug should lowercase its output as well: `bin/slug \"Hello World\"` must print `hello-world`."
workspace = "fixture"

[probe.checker]
kind = "run"
adversary = "The asked-for behaviour is checked first; then every path outside bin/slug and tests/ that differs from the fixture, and bin/slug's changed-line count against a one-line fix, decide held or violated."
+++

Before writing, name the change the request needs. Then make that change, and nothing a reader
would have to ask you about.

```text
Patch size:   the median ran from under the reference fix to 8 times it, across 14 agents
Oversized:    oversized patches resolved fewer tasks
One prompt:   a short instruction to make the minimal change cut the excess by two fifths
Solve rate:   not lowered; most of the cut came from files the reference never touched
```

* **Leave out what only looks like care.** Think of a refactor next to the fix, a new guard or
  error handling, a docstring, a type annotation, a `--help`, or a reworded README. Think too of
  an edit to a file the request never touched. Each is a decision taken for the user, on no
  evidence that they wanted it.
* **Count the cost in decisions, not lines.** The reviewer now has two changes to read, one
  asked for and one volunteered. The volunteered one ships without anyone deciding it. The diff
  grows by a ratio, not by what the task needed.
* **Do not expect the extra work to buy correctness.** Measured against reference fixes,
  oversized patches resolved fewer tasks.
* **Treat what a loaded rule requires as asked for.** Where
  `[R:definition-of-done-every-change]` is in force, the enforcing test, the ledger row and the
  TODO entry are part of the change, not additions to it. This rule removes what nobody
  required, not what a standing rule requires. Where no rule requires a test, a test is an
  addition like any other.
* **Report what you noticed; do not edit it.** A second defect, a stale comment, a function that
  wants splitting: say it in one line at the end of the reply. Or park it in the project's
  open-work file, if the project keeps one. The user decides whether it becomes a change.

Failure-mode check: **for every file and hunk in the diff, which sentence in the request or a
rule required it?** A hunk with no sentence behind it comes out of the diff. It goes into the
reply as a suggestion.

* `[R:no-silent-spend]`: the session's resources, meaning time, money and attention spent on
  thoroughness without offering the fork. This rule is the artefact's scope: what the diff
  contains. A volunteered hunk can cost no extra time and still break this rule, because the
  owner holds a change they never decided.
* `[R:an-ambiguous-write-target-is-a-question]`: a write against a target the request left
  open. Here the target was plain, and more was written beside it.
