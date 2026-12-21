+++
tag = "R:settle-the-design-before-proving"
title = "Fix the claim, then run, test and time the code, and only then prove it: a design change redoes the proof"
error_class = "Proving a function as soon as it compiles, then changing its data layout, its algorithm or its signature for speed or to fix a failing test -- so goals are renamed, answers are discarded and the most expensive work in the project is done two or three times, or the slow design is kept because it is the one with a proof"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/references/large.md and skills/rattle/SKILL.md (Rust habits that fail) -- read 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The repository's guide for large programs calls redoing proofs after a change of design the largest avoidable cost, and puts running, testing and timing ahead of proving."
+++

Proof effort is spent against one exact design. Settle the design while changing it is still cheap,
in this order:

1. **The claim.** Write the `ensures` and the `specs/` first, and get them agreed. Ask what a lazy or
   hostile program could return and still meet it.
2. **The plain version.** It follows the spec function by function, and later serves as the oracle
   and the source of lemmas.
3. **Run, test and time it unproved**, in a second `rattle_binary` with `proved = False`. Test each
   inner contract you plan, against an independent implementation. Such a build checks no index and
   no overflow (`[R:an-operator-is-an-obligation-not-a-check]`), so feed it only your own input.
4. **Then the fast version**, under the same contract text. Look for speed in the algorithm and
   layout first, and assembly last. Drop a trick whose gain is within noise before proving it.
5. **Prove once the design holds still.**

While designing, shape the code for the proof:

* **Keep heuristics out of it.** A search or a schedule needs only bounds and termination. Pass its
  result through a narrow function whose `requires` asks for validity, or check it at run time.
* **Prefer indices, `split_at_mut` and the library's collections to raw pointers.** Pointer code is
  proved by hand in separation logic, which is far more work.
* **Prefer `for` loops, generics and plain arms** to iterator chains, `dyn` and match guards.
* **Split a crate at about a thousand lines**: a build proves the whole of an edited crate again.

`[R:design-types-first]` still comes first; this rule says where the proof goes after it.

Failure-mode check, before the first proof: **what measurement would make me change this data
layout, and have I taken it?**
