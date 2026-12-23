+++
tag = "R:the-rust-dialect-is-not-rust"
title = "A `.rs` file in Rattle compiles under other rules: run its own tests, name its edition, and call through the trait"
error_class = "Moving a Rust crate into Rattle's Rust dialect and assuming that because it compiles and is proved safe it still does what it did -- when method lookup can pick a different method, an older edition's temporaries drop at another time, and comparisons and maps carry no laws, all without a warning, and the verdict is about the code that runs and not the code as read"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/tests/dialect/README.md and rattle/docs/THREAT_MODEL_DETAILS.md (Known bugs in the front end) -- read 2026-12-21"
status = { kind = "partial", by = "pack-test:same-output.sh + pack-detector:rattle_gate.py build", uncovered = "whether the inputs compared reach the behaviour that differs", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The front end is trusted and not proved correct, and its authors list dozens of cases where it silently runs other code than you would expect. Such a program can still get a verdict, because the proof describes the MIR that was produced."
+++

The dialect is sugar over Rattle, with Rattle's library and lookup. It is the easiest way in, and a
port, not a recompile.

* **Bring the crate's tests and compare against `rustc`.** Run the same inputs through both builds
  and diff the output. The verdict cannot see a changed meaning; a differential test can.
* **Name an older edition** (`crate_edition = "2021"`). Unnamed files get 2024's rules, and a lock
  whose guard is a temporary in a block's last expression is then released earlier, silently.
* **Call through the trait where a clash is possible**: `Trait::name(&value)`. The first fitting
  method wins, and the library's extra methods come before your trait's.
* **Do not count on random hashing.** `HashMap::new()` has a fixed seed, so keys that an adversary
  picks can make it quadratic. A server asks for `RandomState`.
* **Comparisons are loose.** The dialect's `Eq`, `Ord` and `Hash` have no laws, and its maps and
  sorting are proved only safe. Import `std::lang::rust::native` where an ordering must be proved.
* **Contracts need a `.rt` file.** A `.rs` file cannot hold one. Move the function that matters into
  a small `.rt` module and verify the rest against it.
* **A root `.rs` file makes its crate unconfined**, and confined code cannot then call its functions.
  Give a library a plain root that re-exports a dialect module.
* **Check for what is missing first**: procedural macros, build scripts, `static mut`, `union`,
  `core::arch`, starting a process, and any target but x86-64 Linux.

This is `[R:verify-through-production-path]` for a compiler: the behaviour to trust is the one
observed from this build, not from the original toolchain's test run.

Failure-mode check: **which test ran the same input through `rustc` and through Rattle and compared
the answers?**
