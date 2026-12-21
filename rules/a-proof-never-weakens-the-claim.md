+++
tag = "R:a-proof-never-weakens-the-claim"
title = "An open goal is answered or reported, never closed by weakening the contract or switching the prover off"
error_class = "Making a Rattle build pass by editing what it claims -- a weaker `ensures`, a stronger `requires`, `proved = False`, an `unproved` module, a new axiom, a `#[total]` quietly dropped -- so the build is green, the diff reads as proof work, and the property somebody asked for is no longer stated anywhere"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop) and rattle/docs/THREAT_MODEL_DETAILS.md (The adversary) -- read 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The checker refuses holes and undeclared axioms in proofs/, so a proof's author has no cheap way to cheat there. The cheap way is one directory over, in the contract, and nothing mechanical can see it: the threat model takes a lazy proof author as its adversary and leaves the contracts and specs for a person to read."
+++

AnTT stops a proof from cheating. Nothing stops a **contract** from being edited until it is easy.
These all turn a red build green without proving what was asked:

* weakening or deleting an `ensures` clause, or a line of `specs/`;
* strengthening a `requires`, which moves the obligation to callers, or to nobody when the only
  callers are unproved;
* `proved = False`, an entry under `unproved`, or an entry under `axioms` in `BUILD.bazel`;
* removing `#[total]` or `#[never_panics]`, or adding `#[partial]` or `#[unconfined]`.

**None of them is allowed as a step in a proof.** Each is a change of specification, made only when
the person who owns the specification asks for it, and in a commit that says so.

When a goal stays open, ask first whether it is **true from the printed facts**:

* If not, a fact is missing or the code has a bug. Strengthen the loop invariant or the callee's
  `ensures` (`[R:a-fact-crosses-a-call-only-if-stated]`), or fix the code.
* If so, prove a lemma, usually a short induction, and add it to the default tactic's rule set.
  Twenty runs or more is normal.
* If it cannot be closed, **report the goal by name and why**. An honest open goal is worth more
  than a verdict on a different claim.

Review the diff of `src/` signatures, `specs/`, `lemmas/` and `BUILD.bazel` by eye. The proofs need
no such review; that is what the checker is for (`[R:review-against-contract-not-plan]`).

Failure-mode check: **compared with the contract before I started, what does this one no longer
promise?**
