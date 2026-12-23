+++
tag = "R:unsafe-stays-behind-a-safe-type"
title = "Put unsafe code in one small module behind a type that cannot be misused"
error_class = "Spreading `unsafe` calls through ordinary code, or exposing a type whose safe methods or public fields can break what its unsafe code relies on, so that the whole program has to be read to know that it is sound"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "compiler:rustc::unsafe_code[forbid] + lint:clippy::not_unsafe_ptr_arg_deref + pack-detector:ast-grep[public-field]", uncovered = "a safe method that breaks the invariant of the type", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. Codified from the Rustonomicon, \"Working with Unsafe\": privacy, not the `unsafe` block, is what limits how much must be read."
+++

An unsafe block relies on facts made true elsewhere: a length, a non-null pointer, a lock that is held.
Whoever can change those facts can cause undefined behaviour from safe code.

* **The module is the boundary.** Private fields limit who can break the invariant to this file
  (`[R:private-fields-only]`). A `len` that the crate can set, beside a raw pointer, has made every line of the
  crate part of the proof.
* **Wrap each foreign function once**, in a safe function that takes and returns Rust types: a slice
  and not a pointer with a length, `Result` and not a code, an owned handle and not an integer.
* **Write the invariant on the type**, and let each `SAFETY` comment cite it.
* **Let types carry the conditions.** `NonNull<T>` for "never null", `&mut self` for "nobody else is
  using it", a lifetime for "not longer than the buffer", a typestate for "only after open"
  (`[R:typestate-for-protocols]`). Each is one sentence fewer to prove.
* **Look for a crate first.** `zerocopy`, `bytemuck`, `rustix`, `socket2` and `windows` have done many of
  these wrappers, and others have read them.
* **Keep it small enough to read in one sitting.** If a change to logic requires a look at unsafe
  code, the boundary is in the wrong place.

Failure-mode check, for each type that uses `unsafe`: **can I cause undefined behaviour from outside
this module without writing `unsafe`?**
