+++
tag = "R:measure-the-claim-not-a-subset"
title = "Match the scope before contradicting a recorded figure"
error_class = "Measuring a subset, comparing it to a claim about the superset, and overwriting a true recorded figure with a false one that now carries a measurement's authority"
home = { kind = "global" }
created = "2026-08-30"
origin = "mined"
status = { kind = "partial", by = "pack-test:figure-has-a-command + pack-test:glob-misses-a-subfolder", uncovered = "whether a measurement made by hand covers the scope that the recorded figure claims", date = "2026-12-23" }
incident = "Incident 2026-08-30 (Design-Architecture-Tool v0.5.5): FEATURES.md, the declared single source of truth for the test count, read '30 PDF tests'. Measured with `cargo test -p dat-shared --features pdf pdf::pdf_tests::` -> 23, and the row was 'corrected' to 23 in the release commit, the release notes and the pushed tree. The crate holds 7 more in `pdf::paint::paint_tests::`; 23 + 7 = 30, exactly as written. `-- --list` was one flag away. Ten green gates, none of which read the row -- now closed for that instance by `scripts/verify.sh` `test_suite_and_count()`, which defines both denominators itself. Ported into this library 2026-09-16 from ~/.claude/CLAUDE.md, where it reached no instruction layer but the one hand-maintained file and no rule could cite it."
published_incident = "A feature ledger, declared to be the single source of truth for a test count, recorded thirty tests in a subsystem. A measurement taken with a module-path filter returned twenty-three, and the row was 'corrected' to twenty-three — in the commit, in the release notes, and in the published tree. The filter had excluded a second module holding the remaining seven; the original figure had been right all along, and the correction replaced it with a false one carrying the authority of a measurement. Listing the tests rather than counting them was one flag away, and would have shown the excluded set at a glance."

[[recurrence]]
date = "2026-11-01"
incident = "stochos-lab, cutting seven hand-written hooks over to relearn's generated scripts by moving them from hooks/ into hooks/relearn/. The gate that had owned this figure's denominator since 2026-08-31 -- verify-deploy.sh's documented hook-suite check, written so it would 'never take a number from a document' -- defined its denominator with a flat glob, hooks/*.sh, and counted with find -maxdepth 1. After the move it measured '95 assertions across 7 of the 8 hooks' and failed FEATURES.md, README.md and CLAUDE.md for stating '14 of the 15', which was still exactly true. The red gate was an instruction to overwrite three true figures with a subset's. The same glob made it resolve 8 of 15 wired paths and pass seven new hook files as tracked when they were not, so the subset was blind in four checks, not one. Caught by asking what the measurement excluded before touching the documents; fixed by making every hook check in the gate read one list, hooks/*.sh plus hooks/relearn/*.sh, proven by a planted unwired file there failing all four. A gate that owns its denominator holds the scope only as long as the scope's shape does not change: a move into a subdirectory narrows a glob without any edit to the gate."
+++

A figure is written down, your measurement disagrees, and you are about to declare the document
wrong. Usually it is. When it is not, you replace a true figure with a false one, and the false one
now carries the authority of having been measured. The rules that tell you to keep documents
current push you there (`[R:doc-currency]`, `[R:repair-the-lying-artefact]`). This is their failure
mode.

```text
Recorded:  thirty tests in a subsystem, in the ledger that owns the count
Measured:  twenty-three, with a module-path filter; the row was "corrected" to 23
Missed:    a second module holding the other seven; the thirty was right
```

* **State the scope the recorded figure claims.** Then show that your measurement covers exactly
  that scope: no wider, no narrower.
* **Name every filter in your measurement.** A filter, an include pattern, a package flag, a module
  path, a date range: each one silently defines a subset. Comparing a subset's count to a
  superset's claim manufactures a discrepancy out of nothing.
* **Prefer an enumeration you can read to a count you can only trust.** A list flag, printing the
  matches, thirty lines you can eyeball: each beats one integer you believe. The excluded set is
  usually visible at a glance in the enumeration, and invisible in the total.
* **Give a load-bearing figure a check that owns its own denominator.** Where a figure is worth
  arguing about, move the scope definition out of the reader's hands and into a gate. The claim and
  the measurement then cannot drift apart.

Failure-mode check: **what would my measurement miss that the claim includes?** If you cannot name
the excluded set, you have not established the scope. You are not entitled to overwrite the number.

The gate is `[R:prefer-by-construction]` applied to a number.
