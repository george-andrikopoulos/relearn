+++
tag = "R:wired-artifact"
title = "A success check consumes a sentinel nothing else can produce"
error_class = "Accepting forgeable evidence in a check, so its green conceals an inert or failed thing"
home = { kind = "global" }
created = "2026-07-20"
origin = "mined"
status = { kind = "partial", by = "pack-test:only-tests-use-it + pack-test:sentinel-has-one-writer + pack-test:check-is-called", uncovered = "whether other evidence that a check accepts could come from a failed run", date = "2026-12-23" }
incident = "Ferridis, 2026-07-20: BackpressureSignal and StreamChunk shipped in v0.4 with five unit tests and sat unwired for two months. The type-level tests made an inert feature look enforced, and the first behaviour-contract draft cited them as the enforcing artefact -- a type's own tests prove the type works, never that anything produces or consumes it. Strengthened 2026-07-21 after a second, sharper instance: a quarterly-review wrapper grepped for a bare date to decide success, matched the header its own miner had just regenerated, and cleared the REVIEW-DUE flag on a run that had failed. Ported into this library 2026-08-25; this repository's charter had listed it as scheduled for migration since Phase A and cited it in prose, so the corpus was citing a rule it did not define."
published_incident = "Two types shipped in a release with five unit tests each and sat unwired for two months. The tests proved the types worked; nothing proved anything produced or consumed them, and the first behaviour contract cited those tests as the enforcing artefact -- so an inert feature read as an enforced one. A sharper second instance followed: a review wrapper decided success by searching for a date, matched a header its own generator had just written, and cleared the review-due flag on a run that had failed. Evidence a check produces itself is not evidence."
+++

A success check must consume a write-once sentinel that nothing else in the system can produce.
Matching a date, a header, a log line or a file's presence checks that something happened. That
is a different claim from the one being made.

```text
Check:   search the output for the date
Run:     failed, after its own generator had rewritten the header with that date
Result:  match found, and the review-due flag cleared on a failed run
```

* **Make the sentinel unique to the artefact class the check verifies.** Emit it as the final act
  of the success path, and write it once.
* **Before wiring any check, ask what else can produce the string it accepts.** If anything at
  all can, the check accepts forgery. It accepts it silently on the day it matters, because the
  failure path is the one that regenerates headers and re-emits dates.
* **Trace a component's enforcement across the seam.** Ask what produces it, what consumes it,
  and whether the cited artefact crosses that seam. If nothing crosses it, the feature is inert.
  The honest ledger entry then says so, rather than naming the component's own tests.
* **Make every check able to fail.** A green check that cannot fail is worse than no check. It
  turns an open question into a settled one, so nobody looks again. The thing it protects then
  degrades behind a signal that says it is fine.

Failure-mode check: **what else in this system can produce the string my check accepts?**

* `[R:verify-through-production-path]`: this rule is its type-level and tooling-level sibling.
* `[R:guarantee-needs-a-reader]`: same family. That rule fires when nothing enforces the claim; this
  one fires when something does and accepts the wrong evidence.
