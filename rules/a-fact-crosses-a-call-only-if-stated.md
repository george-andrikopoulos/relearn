+++
tag = "R:a-fact-crosses-a-call-only-if-stated"
title = "A caller knows a callee's `ensures` and a loop knows its invariant, and nothing else"
error_class = "Expecting the prover to see what a reader sees -- that the function called one line up returns a sorted list, that the loop never changed the length, that a struct's own invariant still holds after a loop wrote a field -- and then fighting the open goal with bigger tactics, when the fact was never stated at the boundary it had to cross"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop, Invariants, Answering goals) and skills/rattle/references/errors.md -- read 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. Verification here is modular by design: that is what lets it scale, and it is why the missing piece of a true but open goal is so often a sentence in a contract and not a stronger tactic."
+++

Rattle checks each function against the **contracts** of the ones it calls, and each loop body
against its **invariant**. Bodies and history are not visible.

* **A caller sees only the `ensures`.** If a goal needs something a callee plainly does, state it on
  the callee. Name each clause (`ensures sorted { .. }`), so callers cite `.ensures.sorted`.
* **A loop forgets everything its invariant omits.** Include the bounds (`now.low ≤ now.high`), the
  lengths that do not change, and the invariant of any struct the loop writes to.
* **Relate a `&mut` to its entry value**: `now.v.old` is its current value inside the loop,
  `now.args.v.old` its value when the function began.
* **Write every loop's invariant first**, then see which goals the tactic leaves.
* **Prefer `for x in xs` with an invariant over what is left** (`now.x-iterator`) to an index loop.
  It matches a spec that recurs on the list, and is the easiest form to prove.
* **Total code needs a measure** for each `while` and `loop`, and a size for each recursive function.
* **An invariant behind a `Model` reaches callers only if an accessor repeats it** in its `ensures`.
* **Tactics do no induction.** A fact about a recursive spec is a lemma by cases with a recursive
  call, `pub`, added to the default tactic's rule set.

A tactic that stops at its own limit has said nothing about the goal. Cut the goal into smaller
typed steps before concluding that it is false.

Failure-mode check, for an open goal: **which printed fact implies it, and if none does, which
contract or invariant should have said so?**
