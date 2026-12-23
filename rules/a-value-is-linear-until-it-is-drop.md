+++
tag = "R:a-value-is-linear-until-it-is-drop"
title = "A Rattle type must be consumed unless it is `Drop` or `Copy`: derive it on plain data, withhold it on an obligation"
error_class = "Meeting the error that a value is lost by adding `Drop` to everything, including the type whose whole purpose was that it must not be forgotten, or by leaving `T`, `dyn Trait` and closure parameters unbounded and then being unable to let one go out of scope -- so either the language's strongest guarantee is switched off by reflex or generic code cannot be written"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Types are linear unless they implement Drop) and rattle/docs/REFERENCE.md (A type is linear unless it has Drop) -- read 2026-12-21; corrected from a run of the compiler at that commit, still the newest, 2026-12-23"
status = { kind = "partial", by = "compiler:the prover + pack-detector:rattle_gate.py obligations", uncovered = "whether every obligation type is on the project's list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. Rust's default is the reverse, so Rust habit meets this error early, and the quickest repair for each instance is the same derive whether or not it is right."
+++

Rust lets any value go out of scope. Plain Rattle does not: a type is **linear** by default and must
be consumed exactly once.

* **Plain data gets `#[derive(Drop)]`** (or `Copy`). That is Rust's usual behaviour and right for
  most structs and enums.
* **An obligation stays linear.** A transaction that must be committed or rolled back, a reply that
  must be sent, a reservation that must be released: leave `Drop` off, and give it consuming
  methods. Forgetting it is then a compile error, where Rust can only warn about an ignored result
  (`[R:make-illegal-states-unrepresentable]`).
* **Bound what generic code drops**: `T: Drop`, `impl Fn(u8) + Drop`, `Box<dyn Shape + Drop>`.
* **Consume by naming every field** in a pattern. Every arm of a `match` must take the linear part,
  an impossible arm included: `Some(_rest) => unreachable!()`, not `Some(_)`.
* **Take linear items with `while let`**; a `for` loop drops its iterator. The emptied collection is linear
  too: end with `xs.destroy_empty()`, or take it as `&mut`. Without that the function is refused.
* **A linear value cannot live across an `await`**, because the future may be dropped there.
* **A type with a linear field cannot be `Drop`**, so the choice propagates outward. Decide it at
  the innermost type.
* **Linearity is not leak freedom.** Safe code can still park a value in a static or an `Rc` cycle,
  so do not rest a security property on it.

In the Rust dialect every declared type can be dropped, so an obligation type belongs in a plain
Rattle module.

Failure-mode check, before adding `Drop` to a type: **if a caller simply forgot this value, would
anything be wrong?**
