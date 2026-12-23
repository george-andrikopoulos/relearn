+++
tag = "R:an-operator-is-an-obligation-not-a-check"
title = "In plain Rattle `+`, `[i]` and `as` are proved and never checked: an unproved build has no bounds check at all"
error_class = "Assuming an index, an addition, a division or a cast in a `.rt` file panics when it goes wrong, as Rust's would, or that a `requires` is asserted on entry -- so a build with proofs skipped, or an unproved caller of a proved library, reads out of bounds or overflows in silence, in code containing no `unsafe`"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Operators need proofs, Skipping proofs), rattle/docs/REFERENCE.md and rattle/tests/dialect/README.md -- read 2026-12-21"
status = { kind = "partial", by = "compiler:the prover", uncovered = "whether a build with proofs off, or an unproved caller, reaches the code", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The same expression, xs[i], aborts on a bad index in one module and reads memory in the next, depending on the module's dialect and the build's flags. Rust's rule that safe code cannot corrupt memory holds here only once the proofs have been checked."
+++

Rattle replaces run-time checks with proof obligations. When the proof is skipped, **nothing takes
the check's place**.

| Module | `a + b`, `xs[i]`, `n as u8` |
|---|---|
| plain Rattle, proved | a goal: no overflow, in bounds, the number fits |
| plain Rattle, `proved = False` or `--unproved` | **no goal and no check** |
| `#![dialect(Rust)]`, or a `.rs` file | overflow and a bad index panic, and an integer cast truncates |

* **Never ship an unproved build, or feed it input that is not yours.** Rattle makes no guarantee for
  one, even for safe code. Use it to iterate and to measure.
* **A `requires` binds only verified callers.** At an edge where the caller is unproved, foreign or
  the outside world, take the raw value, check it in code and return a `Result`
  (`[R:parse-dont-validate]`); the proved core then keeps its `requires`.
* **Say the arithmetic you mean**: `wrapping_add` to wrap, `checked_add` to detect, `strict_add` to
  panic, and the plain operator where it provably fits.
* **Put `#![targets("x86_64-linux")]` at the crate root**, or each goal about `usize` must also hold
  at 32 bits.
* **A proof does not exclude NaN everywhere.** Only the float operators and `f64::sqrt` carry that
  goal; `mul_add`, `hypot`, an iterator's `sum` and a `Simd` lane can still produce one, and a
  float argument may arrive as one.

Failure-mode check, for each index and operator: **if the proofs were skipped in this build, what
happens on the bad value?**
