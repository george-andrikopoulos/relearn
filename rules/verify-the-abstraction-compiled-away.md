+++
tag = "R:verify-the-abstraction-compiled-away"
title = "Verify an absent cost; reputation and a fast benchmark both lie"
error_class = "Claiming an absent cost without reading the emitted code, so a real cost ships as a claimed absence, or work optimised away is reported as absent cost"
home = { kind = "domain", name = "rust" }
created = "2026-08-24"
origin = "codified"
status = { kind = "partial", by = "compiler:const-assertion[size_of] + pack-test:gates/asm-has-no.sh", uncovered = "a cost that nobody listed, or that leaves no name in the assembly", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: ported 2026-08-24 from Pattern 9 of ~/.claude/CLAUDE.md, which states the verification step in prose. Surfaced when the emitted Copilot artefact was audited against that pattern list and ten practices were found to have no rule in this library. Sharpened in the porting: the library already asserted zero cost inside R:newtype-liberally while carrying no rule that such a claim must be checked, which is exactly the shape of an unverified guarantee travelling as a fact."
published_incident = "Codified from standing practice rather than mined from a failure. It surfaced in an audit of an emitted instruction artefact against the hand-written pattern list it was supposed to replace: ten practices were stated in that one hand-maintained layer and had no rule in the library, so they reached a single assistant and travelled to no other tool — which is the failure the library exists to prevent, arriving in the library's own contents. The practice: a zero-cost claim is a property of a particular abstraction under a particular optimiser on a particular profile. It is usually true, which is exactly why it gets asserted instead of checked, and why the cases where it is false survive review. Where the cost is load-bearing, look at what was emitted; where it is not, do not make the claim."
+++

"Zero-cost" is a property of a particular abstraction, under a particular optimiser, on a
particular build profile. In Rust it is usually true. That is why it gets asserted instead of
checked, and why the cases where it is false survive review.

```rust
for _ in 0..N { sum(&data); }                        // unused: may vanish
for _ in 0..N { black_box(sum(black_box(&data))); }  // consumed: runs
```

* **Where the cost is load-bearing, look at what was emitted.** Load-bearing means a hot path,
  a latency budget or an allocation-free claim. Use `cargo asm` for the function, `cargo bloat`
  for the binary, and a benchmark on the profile that actually ships.
* **Measure the profile that ships, not a debug build.** A debug build proves nothing about a
  release binary. A newtype that is free at `opt-level = 3` need not be at `opt-level = 0`;
  the two are different programs.
* **Find the configuration where the claim fails, then bound it or drop the claim.** Ask the
  failure-mode question that `[R:measure-cost-per-task]` states in the general case: under what
  configuration does this cost exactly what it was chosen not to cost? Examples: a
  `#[repr(transparent)]` newtype crossing an FFI boundary, an iterator chain that fails to fuse
  because the closure captures by reference, a generic that is never monomorphised because it
  went out through a trait object.
* **Read the emitted code for a benchmark as readily as for a claim.** The same optimiser runs
  the other way, and that half is more dangerous because it arrives carrying a measurement. A
  microbenchmark whose result is never used, or whose input is a compile-time constant, is dead
  code. The optimiser deletes the work, and the harness times an empty loop.
* **Consume every result through a black box the optimiser cannot see through**:
  `std::hint::black_box`, or JMH's `Blackhole`.
* **Treat a figure at or near zero as a defect report on the harness** until the assembly says
  otherwise. Such a reading means "this did not happen", not "this is fast", and the output
  cannot tell the two apart. An implausibly good number is the only signal. It is also exactly
  what the author was hoping for.
* **Establish an absent cost by reading emitted code.** An absent cost is a fact about emitted
  code, so both halves are one act. Reputation asserts it without measuring. A deleted
  benchmark measures without establishing it.
* **Where the cost is not load-bearing, make no claim at all.** An unverified performance
  assertion in a doc comment is read as a measured one.

Failure-mode check: **did I read the emitted code, on the profile that ships, before claiming
this cost is absent?**

`[R:verify-through-production-path]` applied to code generation: a claim measured on a build the
user never runs is evidence about that build alone.
