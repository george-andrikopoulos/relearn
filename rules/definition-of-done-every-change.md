+++
tag = "R:definition-of-done-every-change"
title = "The definition of done runs on every change, and skips are declared"
error_class = "Calling a change complete when the code works, leaving its five checks to a later pass that never comes, so the standing documents drift one defensible omission at a time"
home = { kind = "domain", name = "project-files" }
created = "2026-08-25"
origin = "codified"
status = { kind = "partial", by = "pack-test:change-ships-with-its-record + pack-test:closed-item-names-its-artefact", uncovered = "whether the tests and documents that came with the change say the right thing", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-25 from ~/.claude/skills/project-discipline/SKILL.md, the artefact that defines the practice. It recurs in this repository's own history rather than being hypothetical: on 2026-08-24 the change that landed R:repair-the-lying-artefact updated the open-work list and skipped the behaviour contract -- check 3 -- leaving two false counts in the ledger, which the next change had to find and repair. The discipline caught it one change late, which is the argument for the pass being mechanical rather than remembered."
published_incident = "Codified from a standing repository discipline rather than mined from a failure. It surfaced in an audit of an emitted instruction pack, which carried no rule about that discipline at all while the type-design half was fully present — so one of the two disciplines the author works by reached every assistant and the other reached none. The practice: a fixed sequence of checks runs on every change rather than at a release, and a skipped one is declared rather than silently dropped. It is not hypothetical even in the repository that codified it: a change landing a rule about lying artefacts updated some of its own documents and not others, on the day that rule shipped."
+++

A change is done only when five checks pass, in order:

1. **Ship the code and its enforcing artefact together.** The type, property or test that locks
   the new behaviour goes in the same change. Never defer it to "tests later". Later is a
   different change, made by someone with less context, competing against new work.
2. **Run the regression pass.** Re-read the behaviour contract, and *run* the enforcing artefacts
   of every feature this change could plausibly touch. A fix that breaks another documented
   feature is not a fix. This check makes the contract protective rather than descriptive.
3. **Update the contract**: a new entry with its artefact, or an existing entry's artefact
   revised.
4. **Sync the charter and the architecture.** Ask explicitly whether the charter could still
   recreate the project, and whether the architecture still describes it. Append any decision
   made to the log, with its why.
5. **Update the open-work list**: clear the done items, and add the work you discovered.

* **State the five results at the end of the task, briefly.** The statement is not ceremony. It
  makes a skipped check visible to the person who can price the skip.
* **When a request conflicts with the discipline, do the request, then declare the skips.** Asked
  to *just patch it quickly*, do the patch. Then say which checks were skipped, and what exposure
  that creates. Never drop the discipline silently, and never block the user with process. The
  skip is the user's call to make. Concealing that it happened is not.
* **Declare a check that does not apply.** Checks 1 and 2 do not apply to every change, and saying
  so is part of doing them. A documentation-only change has no enforcing artefact to ship.
  Declaring a check inapplicable is honest. Quietly omitting it and reporting five greens is the
  failure this rule names.

Failure-mode check: **does the closing statement give all five results, with each skip and each
inapplicable check named?**
