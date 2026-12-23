+++
tag = "R:a-verdict-bounds-no-stack-or-time"
title = "A verdict says nothing about stack, heap, time or side channels: run and measure the proved executable"
error_class = "Skipping tests, load runs or benchmarks because the program is proved -- when a program that exhausts its stack or heap at once meets every contract, a frame that fits in a dev build can overflow at O3, and no clause can bound latency, memory or timing leaks -- so the verified binary dies on its first large input"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md and rattle/docs/THREAT_MODEL_DETAILS.md (What a proved build guarantees, What isn't claimed) -- read 2026-12-21"
status = { kind = "partial", by = "pack-test:run-largest.sh", uncovered = "whether the input tried is the largest one, and what latency was promised", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The threat model prints the counterexample: a body that asks for an impossible allocation meets any ensures, even as total, and one of the repository's own test scripts proves it in place of a solver."
+++

Any run may still abort by running out of stack, heap or threads, and the theorem allows a stack
overflow at any call. So this kind of body meets **every** contract, `#[total]` included:

```rattle
let mut all = std::vec::from_elem(0u8, !0);   // can never be allocated
all.push(0);
```

* **Run the verdict's own executable**, on real and on large inputs. Another build may need less
  stack: some short programs overflow at a recursion depth of about 100 at O3 where a dev build
  goes far deeper, and one local array of 5 MB can be enough.
* **Bound recursion by design.** Use a loop with an explicit stack for depth that input controls. No
  contract can state a stack requirement.
* **A stack overflow prints nothing** and dies by `SIGTRAP`; a panic dies by `SIGILL`. Teach the
  supervisor and the runbook both signals.
* **Where running out of heap must be handled**, use the `try_` methods with a limit on `main`,
  which can rule that abort out.
* **Make no latency, memory or constant-time claim from a proof.** Measure the first two
  (`[R:a-measurement-matches-the-regime-it-reports]`), and do not trust secret-dependent
  cryptography on the strength of a functional proof.
* **An IO contract describes system calls**, not what reached the disk.

Failure-mode check: **what is the largest input the proved executable itself has actually been run
on?**
