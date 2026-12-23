+++
tag = "R:a-proof-never-weakens-the-claim"
title = "An open goal is answered or reported, never closed by weakening the contract or switching the prover off"
error_class = "Making a Rattle build pass by editing what it claims, so the build is green and the property somebody asked for is no longer stated anywhere"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop) and rattle/docs/THREAT_MODEL_DETAILS.md (The adversary) -- read 2026-12-21"
status = { kind = "partial", by = "pack-detector:rattle_gate.py weaken", uncovered = "whether a changed definition that contracts reach outside specs/ and lemmas/ says less", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The checker refuses holes and undeclared axioms in proofs/, so a proof's author has no cheap way to cheat there. The cheap way is one directory over, in the contract, and nothing mechanical can see it: the threat model takes a lazy proof author as its adversary and leaves the contracts and specs for a person to read."
+++

AnTT stops a proof from cheating. Nothing stops a **contract** from being edited until it is easy, and
the diff then reads as proof work.

* **Never do any of these as a step in a proof.** Each turns a red build green without proving what
  was asked:
  * weakening or deleting an `ensures` clause, or a line of `specs/`;
  * strengthening a `requires`, which moves the obligation to callers, or to nobody when the only
    callers are unproved;
  * `proved = False`, an entry under `unproved`, or an entry under `axioms` in `BUILD.bazel`;
  * removing `#[total]` or `#[never_panics]`, or adding `#[partial]` or `#[unconfined]`.
* **Change a specification only when the person who owns it asks**, and in a commit that says so.
* **When a goal stays open, ask first whether it is true from the printed facts.** If it is not, a
  fact is missing or the code has a bug: strengthen the loop invariant or the callee's `ensures`, or
  fix the code.
* **If it is true, prove a lemma**, usually a short induction, and add it to the default tactic's rule
  set. Twenty runs or more is normal.
* **If it cannot be closed, report the goal by name and why.** An honest open goal is worth more than
  a verdict on a different claim.
* **Review the diff of `src/` signatures, `specs/`, `lemmas/` and `BUILD.bazel` by eye.** The proofs
  need no such review; that is what the checker is for.

Failure-mode check: **compared with the contract before I started, what does this one no longer
promise?**

How a missing fact reaches a caller is `[R:a-fact-crosses-a-call-only-if-stated]`. Reviewing against the
contract is `[R:review-against-contract-not-plan]`.
