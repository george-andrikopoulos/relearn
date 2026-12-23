+++
tag = "R:break-the-body-to-test-the-contract"
title = "A contract that proves is tested by breaking the body and watching the build refuse it"
error_class = "Taking a green verdict as evidence that the contract says what was meant, when a clause can be vacuous, bind a variable where it meant to compare, rest on a `requires` no caller can meet, or leave a case of the result unmentioned -- so a wrong body proves just as well and the proof certifies nothing"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (Rust habits that fail), skills/rattle/references/large.md (step 12) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21"
status = { kind = "partial", by = "pack-property:break_body.py", uncovered = "whether a wrong body that is not a constant would also be proved", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. A proof removes doubt about the body and moves all of it onto the statement. The threat model lists dozens of forms of contract that say less than they read and that the compiler accepts with no warning, so the statement needs a check of its own."
+++

A verdict says the body meets the contract. It cannot say the contract is the right one, and a
clause that says too little proves **more** easily than a good one.

* **Plant a bug and expect a refusal.** Return the wrong branch, skip the last element, drop the
  write. If the crate still builds, the contract does not cover that behaviour. Do it once per
  clause, then restore the body.
* **Ask what a lazy body could return.** An `ensures` with only the `Some i` case is met by a
  function that always returns `None`. Cover each case of the result, the new state of every
  `&mut`, and what stays unchanged.
* **Check that each `requires` can be met.** An impossible one proves anything. A proved caller
  with concrete arguments is the evidence.
* **Watch for claims that are always true.** `result ≡ file ⊎ Collision` holds trivially if
  `Collision` says only that some two inputs share a hash, because some always do; name the two.
* **A clause sees nothing inside a `Cell`, a `RefCell`, a `Mutex` or an atomic**, so an equality
  between two of them claims nothing.
* **State the claim independently when the author is not trusted**: a small program with your own
  `ensures`, calling the function, with its own verdict.

This is `[R:evidence-must-discriminate]` applied to a proof: a check that passes on the wrong
program is not evidence about the right one.

Failure-mode check: **which wrong body did I try, and which goal refused it?**
