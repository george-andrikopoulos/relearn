+++
tag = "R:unsafe-code-runs-under-miri"
title = "Tests over unsafe code run under Miri, because a passing test proves nothing about undefined behaviour"
error_class = "Taking a green test run as evidence that unsafe code is sound, when undefined behaviour usually gives the expected result until another compiler version, optimisation level or machine"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-detector:gates/unsafe-needs-miri.sh", uncovered = "an unsafe block that no Miri test reaches", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the unsafe Rust set. With Rust 1.96, five tests over unsafe code passed in a normal run; four of them held undefined behaviour, and Miri reported all four and none in the fifth."
+++

```bash
rustup +nightly component add miri
cargo +nightly miri test -p the-crate-with-unsafe
```

Miri interprets the program and checks each access: bounds, alignment, initialisation, aliasing, data
races and leaks. It sees only what a test executes.

* **Run it on every change to the crate with the unsafe code**, as its own step of the gate. It is far
  slower than a normal run, so keep that crate small (`[R:unsafe-stays-behind-a-safe-type]`).
* **Miri cannot call most foreign functions.** Put them behind a trait or a `cfg(miri)` stub, and test the
  code around them. For the calls themselves use AddressSanitizer
  (`-Zsanitizer=address`, on Linux and macOS).
* **Try several schedules** for code with threads: `MIRIFLAGS="-Zmiri-many-seeds"`. Use `loom` to try all
  of them for a small structure.
* **Test another target** with `--target`: a big-endian and a 32-bit one find assumptions about layout.
* **Write tests for the edges**: empty, one element, full, a panic in the middle, a drop half way.
* **No report is not a proof.** It says that these runs were clean.

Failure-mode check: **which unsafe block does no Miri test execute?**
