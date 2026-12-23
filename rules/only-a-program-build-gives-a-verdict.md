+++
tag = "R:only-a-program-build-gives-a-verdict"
title = "Done means `bazel build` of the program exited 0: a dev run, an unproved build and a library that builds are not verdicts"
error_class = "Reporting Rattle code as proved after `NAME.dev` printed no open goal, after a build with `proved = False` or `--unproved` succeeded, or after a library built -- when the first gives no verdict and leaves the tests out, the second checks nothing at all, and the third can still carry a false contract that only a whole program's verdict would refuse"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop), rattle/docs/GUIDE.md and rattle/docs/THREAT_MODEL.md (Known holes) -- read 2026-12-21"
status = { kind = "partial", by = "pack-detector:verdict.sh, hit + pack-detector:rattle_gate.py build", uncovered = "whether a person who says \"proved\" ran the build that gives a verdict", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. Several commands print success for the same crate and only one of them is the claim. The quick one is what an author runs all day, so it is the one whose silence gets reported."
+++

Several commands succeed on a Rattle crate, and they claim different things:

| Command | What success means |
|---|---|
| `bazel run //PACKAGE:NAME.dev` | No open goal in what was rechecked. **No verdict**, and tests are left to `NAME.tests.dev`. |
| the same with `-- --only PREFIX` | The above, for some functions |
| `rattle build --unproved`, or `proved = False` | It compiled. **Nothing was proved**, and even safe code can corrupt memory. |
| `bazel build` of a library | Its proofs check, given what they assume of `unproved` modules and foreign functions |
| `bazel build` of a program | A verdict: the executable meets `main`'s contract, given the trusted base |

* **Iterate with `.dev`; finish with `bazel build`.** Say which one ran when reporting.
* **Rely on a library's contract only from a verified program.** Some checks run only on a whole
  program. A library with no consumer needs a small proved program that calls it.
* **Search the build files before believing a green build**: `proved = False`, `unproved`,
  `axioms`. Each narrows the claim, and none of them turns the build red.
* **Read the verdict's printed axioms.** A passing build prints nothing else about its proofs.

This is `[R:verdict-survives-the-channel]` for a toolchain with several success channels.

Failure-mode check: **which command produced the exit 0 I am about to call proved, and which
modules did it leave out?**
