+++
tag = "R:an-unsafe-block-states-its-proof"
title = "Every unsafe block says why it is sound, and holds one operation"
error_class = "Writing `unsafe { .. }` around several lines with no reason given, so that nobody can check it, and a later change breaks a condition that was never written down"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::undocumented_unsafe_blocks + lint:clippy::multiple_unsafe_ops_per_block + pack-detector:ast-grep[safety-without-a-reason]", uncovered = "whether the stated reason is true", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. Codified from the standard library's own practice and clippy's `undocumented_unsafe_blocks`, which reported both undocumented blocks in a sample crate."
+++

`unsafe` does not switch checks off. It moves them from the compiler to you. The comment is the check.

```rust
// SAFETY: `index < self.len` was tested above, and the first `len` slots are
// initialised, which is this type's invariant.
let value = unsafe { self.slots.get_unchecked(index).assume_init_ref() };
```

* **Answer the callee's `# Safety` section point by point.** "The pointer is valid" repeats the
  question. Say which line made it valid, and what keeps it so.
* **One operation to a block**, so that each reason belongs to one act.
* **An `unsafe fn` lists what its caller must guarantee**, under `# Safety`. Its body still uses
  `unsafe` blocks. Edition 2024 warns where they are missing.
* **Mark a function `unsafe` if any argument can make it unsound**, even when every caller today is
  careful. A safe function must be sound for everything that compiles.
* **Turn the lints on**: `clippy::undocumented_unsafe_blocks`,
  `clippy::multiple_unsafe_ops_per_block`, and `unsafe_code = "forbid"` in each crate that needs none.
* **Speed is a reason only with a measurement** (`[R:verify-the-abstraction-compiled-away]`). Often the
  optimiser had already removed the bounds check.

Failure-mode check, for each block: **which later change elsewhere would make this comment false, and
would whoever makes it see it?**
