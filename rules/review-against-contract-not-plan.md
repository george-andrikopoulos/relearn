+++
tag = "R:review-against-contract-not-plan"
title = "Review a change against the behaviour contract, never against the plan that produced it"
error_class = "Reviewing a change against the plan, specification or template that produced it, so a defect copied faithfully from that material passes, because the same document sets the standard"
home = { kind = "global" }
created = "2026-09-19"
origin = "mined"
status = { kind = "partial", by = "pack-detector:review-names-its-contract", uncovered = "whether the reviewer judges by the contract it was given, and any review in the same session", date = "2026-12-23" }
incident = "2026-07-16, the mesh-watchdog build. Every one of the four Important findings and the single Critical originated in plan-template code that implementers had transcribed faithfully, and every one of them was caught by a reviewer holding the project's FEATURES.md rather than the plan. Reviewers armed only with the plan approved the diff, correctly by their own lights: the code matched what the plan said to write. The Critical was a stopped service mapped to a zero-valued age, which an anti-thrash gate then read as \"too young to restart\" and suppressed the restart forever -- the exact recovery the tool existed to perform. Every per-task review passed it; only the whole-branch review against the behaviour contract caught it. The plan was not careless. It was unreviewed input that arrived wearing the authority of a design document, and its authorship cannot grade its own work."
+++

Plan code, scaffold code and reference implementations are **unreviewed input**. A faithful
transcription of a defective template is still a defect. Review is worst at seeing the
transcription: the diff matches its instructions exactly, so every local question a reviewer asks
has a satisfying answer.

* **Review a change against the behaviour contract**, never against the plan or the template that
  produced it.
* **Arm the reviewer with the contract, not the intent.** Ask *what does this system now promise,
  and does this change keep every one of those promises*. Do not ask *does this match what we said
  we would build*. The two questions diverge exactly where a plan is wrong, which is the only case
  where review had anything to catch.
* **Do not let a plan grade its own work.** If the same document supplies both the instruction and
  the standard of correctness, review reduces to checking transcription accuracy.
* **Where a plan is the only artefact, say so in the review.** Say it out loud, so the approval does
  not imply more than it checked.
* **Read the whole change against the whole contract in one pass.** The failure survives a
  per-item review and dies at the whole-change one. Each task, judged against its own slice of the
  plan, is correct. The contract violation becomes visible only against the entire feature set.
  Where a change spans several tasks, one pass must read all of it.

Failure-mode check, before approving: **what did I compare this against, and could that thing
itself be wrong?** If the answer is the plan, the specification or the ticket, the contract has not
been consulted yet.
