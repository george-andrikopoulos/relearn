+++
tag = "R:newtype-liberally"
title = "Newtype liberally: distinct concepts get distinct types"
error_class = "Passing a bare primitive across a function boundary, so two values the domain treats as different are interchangeable to the compiler and can be swapped silently"
home = { kind = "domain", name = "rust" }
created = "2026-08-22"
origin = "codified"
status = { kind = "partial", by = "type:tuple-struct-with-a-private-field + pack-detector:ast-grep[same-primitive-twice] + lint:clippy::fn_params_excessive_bools[max-fn-params-bools=1]", uncovered = "a concept passed as one bare primitive, and private functions", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-22 from the standing rust-typedd discipline (~/.claude/skills/rust-typedd/SKILL.md, Core practices, revised 2026-07-22) and Pattern 1 of ~/.claude/CLAUDE.md, both of which state it in prose with the Miles/Kilometers example. Ported because the Rust discipline had two homes -- that skill and this corpus -- with four rules already stated in both, which is the one-home-per-rule violation this tool exists to prevent."
published_incident = "Codified from a standing type-design discipline rather than mined from a failure — deliberate policy, stated in prose in a hand-maintained layer for months before it became a rule that could travel. The practice: every domain concept gets its own type even when the representation is identical, so a unit mix-up cannot be written rather than being caught in review — and the one that is not caught in review is the expensive one. The cost is ordinarily nothing, which is why the exception has its own rule about verifying rather than asserting it."
+++

Every domain concept gets its own type, even when the underlying representation is identical.

```rust
struct Miles(f64);
struct Kilometers(f64);
fn trip(distance: Miles) {}

trip(Kilometers(5.0)); // error[E0308]: mismatched types (rustc 1.99.1)
```

* **Wrap each concept in its own type.** Write `Miles(f64)` and `Kilometers(f64)`, `Host(String)`
  and `Port(u16)`. Never pass two bare `f64`s, or a `String` and a `u16` whose order only a human
  remembers.
* **Carry the newtype everywhere after the boundary mints it.** Do not unwrap it back to the
  primitive.
* **Expect no runtime cost, and check that where the cost is load-bearing.** Newtypes are
  ordinarily zero-cost: they compile to the same machine code as the primitive. The only thing
  they add is the compile error you want. Where that cost is load-bearing,
  `[R:verify-the-abstraction-compiled-away]` requires the claim to be checked rather than
  repeated.
* **Make the mix-up unwritable.** The unit mix-up that cannot be written is cheaper than the one
  caught in review, and far cheaper than the one that is not.

Failure-mode check: **if two arguments of this function are swapped, does the call still compile?**

`[R:parse-dont-validate]` is where the newtype comes from: the boundary mints it as a witness.
This rule is about carrying it everywhere afterwards.
