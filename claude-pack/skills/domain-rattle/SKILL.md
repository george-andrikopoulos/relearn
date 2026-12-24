---
name: domain-rattle
description: "Engineering discipline for working in rattle. Covers: a fact crosses a call only if stated; rattle is a research preview; settle the design before proving; a clause is antt not rust; a foreign contract is an axiom; a name in a clause pattern binds; a proof never weakens the claim; a rattle name is copied not guessed; a rattle panic runs no destructor; a value is linear until it is drop; a verdict bounds no stack or time; a verdict is of the sources it read; an operator is an obligation not a check; break the body to test the contract; only a program build gives a verdict; proved safe is not proved correct; the rust dialect is not rust"
---

# domain: rattle rules

## Inside a clause's braces the language is AnTT: naturals stop at 0, division by 0 is 0, and a Bool is not a claim [R:a-clause-is-antt-not-rust]

> Partly held by compiler:the prover + pack-detector:rattle_gate.py clauses where the controls pack is installed; whether a well-typed clause means in AnTT what it seems to say in Rust is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (How clauses see values), rattle/docs/GUIDE.md (Contracts) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21.

A clause never runs. It is a proposition about mathematical values, in AnTT's syntax:

| Code | In a clause |
|---|---|
| `u8` to `u64`, `usize` | `ℕ`. **`a - b` stops at 0, and `a / 0` is 0.** |
| `i32` and other signed types | `ℤ`, with its own operators: `x <ℤ pos 100`, `x +ℤ pos 1` |
| `f(a, b)`, `xs.len()` | `f a b`, `length xs.now` |
| `a & b`, `x << k` on `u32` | `bit_and a b`, `x * 2 ^ k % 2 ^ 32`. **`^` is a power.** |
| `bool` | `Bool`, a value and not a claim: `result ≡ true ↔ a < 3`, or `result ≡ ltb a 3` |
| `x: &T` | `x.now` |
| `x: &mut T` | `x.old` at the call, `x.new` when the borrow ends |
| `--` | a comment to the end of the line |

* **State subtraction so truncation cannot hide.** `result ≡ a - b` also holds of a result of 0
  when `b > a`. Write `result + b ≡ a`, or carry `b ≤ a` beside it.
* **State a divisor's non-zero condition** instead of relying on the quotient to express it.
* **`.new` of a `&mut` belongs in an `ensures`.** In a `requires` or an invariant it can make the
  contract empty, and the compiler's check for that reads only the text, so it misses forms.
* **A clause sees only** the function's parameters, `result`, the prelude, `specs.NAME`,
  `types.NAME` and what a `ghost { from .. use .. };` brings. It cannot call a Rattle function;
  the vocabulary goes in `specs/`.

The truncating minus is `[R:no-sentinel-values]` in arithmetic: 0 stands both for zero and for
*not representable*.

Failure-mode check, for each `-` and `/` in a clause: **what does it say when the right side is
larger, or zero?**

## A caller knows a callee's `ensures` and a loop knows its invariant, and nothing else [R:a-fact-crosses-a-call-only-if-stated]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop, Invariants, Answering goals) and skills/rattle/references/errors.md -- read 2026-12-21.

Rattle checks each function against the **contracts** of the ones it calls, and each loop body
against its **invariant**. Bodies and history are not visible.

* **A caller sees only the `ensures`.** If a goal needs something a callee plainly does, state it on
  the callee. Name each clause (`ensures sorted { .. }`), so callers cite `.ensures.sorted`.
* **A loop forgets everything its invariant omits.** Include the bounds (`now.low ≤ now.high`), the
  lengths that do not change, and the invariant of any struct the loop writes to.
* **Relate a `&mut` to its entry value**: `now.v.old` is its current value inside the loop,
  `now.args.v.old` its value when the function began.
* **Write every loop's invariant first**, then see which goals the tactic leaves.
* **Prefer `for x in xs` with an invariant over what is left** (`now.x-iterator`) to an index loop.
  It matches a spec that recurs on the list, and is the easiest form to prove.
* **Total code needs a measure** for each `while` and `loop`, and a size for each recursive function.
* **An invariant behind a `Model` reaches callers only if an accessor repeats it** in its `ensures`.
* **Tactics do no induction.** A fact about a recursive spec is a lemma by cases with a recursive
  call, `pub`, added to the default tactic's rule set.

A tactic that stops at its own limit has said nothing about the goal. Cut the goal into smaller
typed steps before concluding that it is false.

Failure-mode check, for an open goal: **which printed fact implies it, and if none does, which
contract or invariant should have said so?**

## A foreign function's contract is assumed, not proved, and one false axiom voids the whole verdict [R:a-foreign-contract-is-an-axiom]

> Partly held by compiler:the prover, axioms = + pack-detector:verdict.sh, axioms.lock where the controls pack is installed; whether each axiom in the committed list is true of the C code is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md (With foreign code, With axioms in proofs) and rattle/docs/THREAT_MODEL_DETAILS.md (With foreign code) -- read 2026-12-21.

Every foreign function is a hole in the proof, exactly as wide as its declared contract is wrong.

* **Silence is a claim.** A safe foreign function with no clause is assumed to be safe for all
  arguments, to return valid values of its types and not to exit. One that takes a raw pointer with
  no starred clause is assumed to touch nothing there. So with `memset` declared `safe`, a
  caller that passes a `MaybeUninit`'s `as_mut_ptr()` can prove that it kept its old contents.
* **Take a `&mut` where C writes**, or ask for the bytes with `requires*`. Do not pass a bare
  pointer and leave the rest to a comment.
* **Write only what the C documentation guarantees**, called from any threads at once, including on
  an error return. Leave out what merely happens to hold.
* **Read an axiom as the logic means it.** Everything that lets a contract say less than it reads
  (`[R:a-name-in-a-clause-pattern-binds]`) lets an axiom assume **more**.
* **Check the axiom list like a lock file.** The verdict prints every axiom and writes
  `NAME.verdict.axioms`. Commit the expected list and fail CI on any difference. If the file and
  the printed list disagree, the printed one is right.
* **The same applies to `axioms = [..]`** in a build file, such as excluded middle and choice. Every
  dependent crate must list them, and the verdict holds only if they do.
* **The claim gets weaker as well.** With foreign code, the verdict covers MIR and not the
  executable, so the backend's handling of it, the linker and libc are trusted too.

Keep foreign calls in one small crate, so there is one place to read.

Failure-mode check: **for each line of the axiom list, what would I show a sceptic to justify it?**

## In a clause's pattern a constant, variant or literal can bind a fresh variable: compare with `≡` instead [R:a-name-in-a-clause-pattern-binds]

> Partly held by pack-detector:rattle_gate.py patterns where the controls pack is installed; whether a lower-case or misspelled name in a pattern was meant to match is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md (Known holes, Misleading contracts) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21.

In Rust, a constant in a pattern compares. In a Rattle clause, which is AnTT, a name that is not a
constructor in scope **binds**:

| In a clause | What it matches |
|---|---|
| `Some LIMIT ↦ ..` | any `Some`, its content now called `LIMIT` |
| `Some 1u8 ↦ ..`, `Some -1 ↦ ..`, `Some 'a' ↦ ..` | any `Some`: a suffix, a sign or quotes make it a name |
| `Some Color::Red ↦ ..` on an `Option<&Color>` | any `Some`: the value is a reference, not the enum |
| `x∷[]` with no spaces | any list: it is one variable |
| a constructor misspelled or not imported, after the first case | everything left: it is a variable |

* **Compare, don't match, against a known value**: `result ≡ Some types.LIMIT`, or bind on purpose
  and then compare, `Some k ↦ k ≡ types.LIMIT`.
* **Constants come from `types`**, by module path: the crate root's is `types.LIMIT`, a module's is
  `types.window-LIMIT`. `types.LIMIT` written inside `window` is still the root's.
* **Write a constructor by its path**, `types.Green`. A misspelled path is an error in any case; a
  misspelled bare name is refused only in the first.
* **Put spaces around every operator**, in patterns and in expressions. `n+1` is a name.
* **Suspect the arm that proved for free.** Nothing warns, so the test is
  `[R:break-the-body-to-test-the-contract]`: return the wrong constant and expect a refusal.

Failure-mode check, for every name in a clause's pattern: **did I mean to introduce it, or to
compare with it?**

## An open goal is answered or reported, never closed by weakening the contract or switching the prover off [R:a-proof-never-weakens-the-claim]

> Partly held by pack-detector:rattle_gate.py weaken where the controls pack is installed; whether a changed definition that contracts reach outside specs/ and lemmas/ says less is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop) and rattle/docs/THREAT_MODEL_DETAILS.md (The adversary) -- read 2026-12-21.

AnTT stops a proof from cheating. Nothing stops a **contract** from being edited until it is easy, and
the diff then reads as proof work.

* **Never do any of these as a step in a proof.** Each turns a red build green without proving what
  was asked:
  * weakening or deleting an `ensures` clause, or a line of `specs/`;
  * strengthening a `requires`, which moves the obligation to callers, or to nobody when the only
    callers are unproved;
  * `proved = False`, an entry under `unproved`, or an entry under `axioms` in `BUILD.bazel`;
  * removing `#[total]` or `#[never_panics]`, or adding `#[partial]` or `#[unconfined]`.
* **Change a specification only when the person who owns it asks**, and in a commit that says so.
* **When a goal stays open, ask first whether it is true from the printed facts.** If it is not, a
  fact is missing or the code has a bug: strengthen the loop invariant or the callee's `ensures`, or
  fix the code.
* **If it is true, prove a lemma**, usually a short induction, and add it to the default tactic's rule
  set. Twenty runs or more is normal.
* **If it cannot be closed, report the goal by name and why.** An honest open goal is worth more than
  a verdict on a different claim.
* **Review the diff of `src/` signatures, `specs/`, `lemmas/` and `BUILD.bazel` by eye.** The proofs
  need no such review; that is what the checker is for.

Failure-mode check: **compared with the contract before I started, what does this one no longer
promise?**

How a missing fact reaches a caller is `[R:a-fact-crosses-a-call-only-if-stated]`. Reviewing against the
contract is `[R:review-against-contract-not-plan]`.

## Read the skill in the pinned checkout and copy names from the build's output: Rattle is not Rust, and AnTT is not Lean or Agda [R:a-rattle-name-is-copied-not-guessed]

> Partly held by compiler:the prover where the controls pack is installed; whether a name was looked up before it cost a build is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), the root agent instructions, skills/rattle/SKILL.md and skills/antt/SKILL.md -- read 2026-12-21.

Rattle looks like Rust, and its contracts look like Agda. Both resemblances mislead, and no
assistant should be assumed to know either language from training: it was released on
2026-12-17.

* **Read before writing**, from the checkout the project is pinned to, so the text matches the
  compiler: `skills/rattle/SKILL.md` for `.rt` files, contracts and proofs,
  `skills/antt/SKILL.md` for `.antt` files, and `rattle/docs/GUIDE.md` once.
* **Copy goal and fact names from the build's output.** They are made from the code's shape: a
  loop over `while n > i` is `loop-n`, and a repeated name gains `-2`. Renaming a variable
  renames goals. A label (`'scan: while`) and a named clause (`ensures hit { .. }`) give names
  that survive an edit.
* **Do not search for `needs`, `given`, `goals`, `contracts` or `types`.** They are generated and
  no file holds their text. A deliberately wrong field, `record { zzz = tt }`, makes the error
  list the real ones.
* **Search for a lemma before proving one, and never cite one unseen.** `grep -R` over
  `antt/lib` and `rattle/library/*/specs`, or read `skills/rattle/references/lemmas.md`.
* **An `.antt` file imports nothing by itself**, not even `ℕ`, `≡` or `<`. A missing import is the
  most common error, and says nothing about the proof.
* **Blog posts and unofficial guides are not the reference.** Where one disagrees with the pinned
  checkout, the checkout is right (`[R:check-the-claim-you-inherit]`).

Failure-mode check, for each name just written: **which file in the checkout, or which line of
the last build's output, did it come from?**

## A panic kills the process without unwinding: nothing that must happen may live only in a destructor [R:a-rattle-panic-runs-no-destructor]

> Partly held by compiler:the prover, #![never_panics] + pack-detector:rattle_gate.py roots where the controls pack is installed; whether outside state survives a death without destructors is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Panics abort, Threads) and rattle/docs/REFERENCE.md (A panic aborts) -- read 2026-12-21.

There is no unwinding in Rattle. A panic, on any thread, ends the **process** by `SIGILL`, and no
destructor runs.

* **Return a `Result` for anything a caller could handle.** A panic cannot be caught anywhere, so one
  bad request takes every other one with it.
* **Mark code `#[never_panics]`** where an abort is unacceptable, and `#![never_panics]` for a crate.
  It is a proof, so it replaces the review comment asking whether a line can panic.
* **Make external state safe against sudden death**, not tidied by `Drop`: write to a temporary name
  and rename, make startup clean what the last run left, and let the peer time a lease out. A power
  cut needs the same.
* **Isolate with a process**, supervised from outside, where Rust would isolate with a thread and
  `catch_unwind`. Neither `lock()` nor `join()` returns a panic to unwrap.
* **Expect silence.** `panic!` and `assert!` print a message only in an unconfined crate, generally
  one in the Rust dialect, and `#[unconfined]` on `main` does not make a crate one. Record what
  matters before the point of failure, and read `SIGILL` as a panic in the runbook.
* **`#[test]` functions are proved too** and inherit `#![total]`; a test that asserts needs
  `#[partial]`.

Failure-mode check, for each destructor: **if the process vanished on the line before it, what stays
wrong, and who repairs it?**

## A Rattle type must be consumed unless it is `Drop` or `Copy`: derive it on plain data, withhold it on an obligation [R:a-value-is-linear-until-it-is-drop]

> Partly held by compiler:the prover + pack-detector:rattle_gate.py obligations where the controls pack is installed; whether every obligation type is on the project's list is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Types are linear unless they implement Drop) and rattle/docs/REFERENCE.md (A type is linear unless it has Drop) -- read 2026-12-21; corrected from a run of the compiler at that commit, still the newest, 2026-12-23.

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

## A verdict says nothing about stack, heap, time or side channels: run and measure the proved executable [R:a-verdict-bounds-no-stack-or-time]

> Partly held by pack-test:run-largest.sh where the controls pack is installed; whether the input tried is the largest one, and what latency was promised is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md and rattle/docs/THREAT_MODEL_DETAILS.md (What a proved build guarantees, What isn't claimed) -- read 2026-12-21.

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

## Rebuild clean, from sources nobody edited during the build, before relying on a verdict [R:a-verdict-is-of-the-sources-it-read]

> Partly held by pack-detector:verdict.sh, a dirty tree + pack-detector:verdict.sh, a file saved during the build where the controls pack is installed; whether the build cache is shared with someone you do not trust is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), README.md (Security considerations), rattle/docs/THREAT_MODEL.md (Known holes) and rattle/docs/THREAT_MODEL_DETAILS.md (The adversary) -- read 2026-12-21.

A proof checker is only as good as the files it was shown. Several known holes are about **which**
files those were:

* **Do not edit during a verifying build.** A file saved while it is being verified can get a verdict
  for its earlier text, under Bazel too. If it happened, delete the build's outputs and caches and
  build again. An agent with a build in the background waits for it, or works in another worktree.
* **Take the verdict that counts in CI**, from a clean checkout of the commit that nothing else
  writes to.
* **Never share AnTT's or Bazel's cache with a party you do not trust.** A forged entry is not
  defended against. Nor is a hostile Bazel module: any module you depend on can change the rules or
  the checked results, even if you use none of its targets.
* **Verify through Bazel, not by running the prover's steps by hand.** The authors know of no
  stale-file fault under Bazel. By hand, after changing or moving anything in a library, delete
  every checked file and each step's `.cache` folder, and rebuild every step.
* **Copy an untrusted library's files under your own build file** rather than depending on its
  module.
* **Record the toolchain's commit with the verdict**, and re-verify after moving it.

This is `[R:anchor-outside-the-checked-partys-reach]` for a build cache: whoever can write it can
write the answer.

Failure-mode check: **from which commit, which toolchain commit and which cache did this verdict
come?**

## In plain Rattle `+`, `[i]` and `as` are proved and never checked: an unproved build has no bounds check at all [R:an-operator-is-an-obligation-not-a-check]

> Partly held by compiler:the prover where the controls pack is installed; whether a build with proofs off, or an unproved caller, reaches the code is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Operators need proofs, Skipping proofs), rattle/docs/REFERENCE.md and rattle/tests/dialect/README.md -- read 2026-12-21.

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

## A contract that proves is tested by breaking the body and watching the build refuse it [R:break-the-body-to-test-the-contract]

> Partly held by pack-property:break_body.py where the controls pack is installed; whether a wrong body that is not a constant would also be proved is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (Rust habits that fail), skills/rattle/references/large.md (step 12) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21.

A verdict says the body meets the contract. It cannot say the contract is the right one, and a
clause that says too little proves **more** easily than a good one.

* **Plant a bug and expect a refusal.** Return the wrong branch, skip the last element, drop the
  write. If the crate still builds, the contract does not cover that behaviour. Do it once per
  clause, then restore the body.
* **Ask what a lazy body could return.** An `ensures` with only the `Some i` case is met by a
  function that always returns `None`. Cover each case of the result, the new state of every
  `&mut`, and what stays unchanged.
* **Check that each `requires` can be met.** An impossible one proves anything. A proved caller
  with concrete arguments is the evidence.
* **Watch for claims that are always true.** `result ≡ file ⊎ Collision` holds trivially if
  `Collision` says only that some two inputs share a hash, because some always do; name the two.
* **A clause sees nothing inside a `Cell`, a `RefCell`, a `Mutex` or an atomic**, so an equality
  between two of them claims nothing.
* **State the claim independently when the author is not trusted**: a small program with your own
  `ensures`, calling the function, with its own verdict.

This is `[R:evidence-must-discriminate]` applied to a proof: a check that passes on the wrong
program is not evidence about the right one.

Failure-mode check: **which wrong body did I try, and which goal refused it?**

## Done means `bazel build` of the program exited 0: a dev run, an unproved build and a library that builds are not verdicts [R:only-a-program-build-gives-a-verdict]

> Partly held by pack-detector:verdict.sh, hit + pack-detector:rattle_gate.py build where the controls pack is installed; whether a person who says "proved" ran the build that gives a verdict is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop), rattle/docs/GUIDE.md and rattle/docs/THREAT_MODEL.md (Known holes) -- read 2026-12-21.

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

## A function with no contract is proved free of undefined behaviour, and may still panic, hang or be wrong [R:proved-safe-is-not-proved-correct]

> Partly held by pack-detector:rattle_gate.py silent + compiler:the prover, #![total] where the controls pack is installed; whether an ensures that is there says what the reader cares about is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Starting without proofs, Contracts) and rattle/docs/THREAT_MODEL.md (What a verified build guarantees) -- read 2026-12-21.

What a verdict claims is what the contract says, and an empty contract says little:

| Written | Proved |
|---|---|
| nothing | no undefined behaviour, and no IO except through its arguments or a static; **may panic or never return** |
| `#[never_panics]` | and it does not panic |
| `#[total]` | and it terminates, if no thread is starved; so it does no IO |
| `ensures { Q }` | and `Q` holds **if it returns** |
| `#[unconfined]` | it may exit and do any IO, and an unconfined `main` can promise nothing |

* **Report the property, not the word.** "Proved free of undefined behaviour", or "proved to return
  an index that holds the key, and to terminate". Never a bare "verified".
* **`ensures` without `#[total]` is met by an endless loop.** If the answer must arrive, claim both.
* **Marks on generic code are conditional.** `#[total]` on a generic function assumes it of every
  method its bounds supply.
* **Keep the contract off `main` when `main` prints.** `println!` needs `#[unconfined]`. Put the
  claim on the function that `main` calls, or contract the IO itself as
  `rattle/tests/programs/cat` does.
* **The library is mostly proved safe, not specified.** Many methods have no functional contract
  yet, so a claim that depends on one cannot be proved. Read its source before designing around it.

This is `[R:measure-the-claim-not-a-subset]` in the other direction: do not widen a result past
what was checked.

Failure-mode check: **if this function returned a constant, or never returned, which clause would
refuse it?**

## Rattle is an unmaintained research preview: pin its commit, record why it was chosen, and keep it out of production [R:rattle-is-a-research-preview]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), README.md, rattle/README.md, rattle/docs/GUIDE.md (What is missing) and rattle/docs/THREAT_MODEL.md -- read 2026-12-21.

At the commit this set was written from, the README reads: research preview, not maintained, not
accepting contributions, not security audited, not for production, and not for deployment or
verification of untrusted or malicious code. Read the current one before relying on any of this.

* **Use it for research, learning and experiments**, or as an independent implementation to test
  another one against. For a production component, propose a maintained language and say why. If the
  owner still chooses Rattle, that is a decisions-log entry with the rejected alternative
  (`[R:price-every-dependency]`).
* **Pin the full commit** of `anthropics/rattle`, and record it beside every claim that something is
  proved.
* **Treat forks, ports and `rattle-*` crates as separate, unvetted dependencies.** The backend's
  theorem is about x86-64 Linux, so a port to anything else is outside it.
* **State the trusted base when stating the result**: AnTT, the front end from source to MIR, the
  definitions and library contracts, the x86 and Linux model, the driver, the `rattle` executable and
  the build. The front end is known to miscompile some programs.
* **Check that the project fits before starting**: x86-64 Linux only, no package manager, a
  Bazel monorepo assumed, and some safe code for which no proof can be generated. Building the
  compiler takes four to six hours and 32 GiB of memory, so look for an existing
  `rattle/build/rattle` first.
* **Expect this set to age.** Every rule here describes one commit. When the pin moves, re-read the
  guide and the threat model against it (`[R:doc-currency]`).

Failure-mode check: **if this component failed in production, who fixes the compiler?**

## Fix the claim, then run, test and time the code, and only then prove it: a design change redoes the proof [R:settle-the-design-before-proving]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/references/large.md and skills/rattle/SKILL.md (Rust habits that fail) -- read 2026-12-21.

Proof effort is spent against one exact design. Settle the design while changing it is still cheap,
in this order:

1. **The claim.** Write the `ensures` and the `specs/` first, and get them agreed. Ask what a lazy or
   hostile program could return and still meet it.
2. **The plain version.** It follows the spec function by function, and later serves as the oracle
   and the source of lemmas.
3. **Run, test and time it unproved**, in a second `rattle_binary` with `proved = False`. Test each
   inner contract you plan, against an independent implementation. Such a build checks no index and
   no overflow (`[R:an-operator-is-an-obligation-not-a-check]`), so feed it only your own input.
4. **Then the fast version**, under the same contract text. Look for speed in the algorithm and
   layout first, and assembly last. Drop a trick whose gain is within noise before proving it.
5. **Prove once the design holds still.**

While designing, shape the code for the proof:

* **Keep heuristics out of it.** A search or a schedule needs only bounds and termination. Pass its
  result through a narrow function whose `requires` asks for validity, or check it at run time.
* **Prefer indices, `split_at_mut` and the library's collections to raw pointers.** Pointer code is
  proved by hand in separation logic, which is far more work.
* **Prefer `for` loops, generics and plain arms** to iterator chains, `dyn` and match guards.
* **Split a crate at about a thousand lines**: a build proves the whole of an edited crate again.

`[R:design-types-first]` still comes first; this rule says where the proof goes after it.

Failure-mode check, before the first proof: **what measurement would make me change this data
layout, and have I taken it?**

## A `.rs` file in Rattle compiles under other rules: run its own tests, name its edition, and call through the trait [R:the-rust-dialect-is-not-rust]

> Partly held by pack-test:same-output.sh + pack-detector:rattle_gate.py build where the controls pack is installed; whether the inputs compared reach the behaviour that differs is held by this instruction alone, and without the pack so is the whole rule.

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/tests/dialect/README.md and rattle/docs/THREAT_MODEL_DETAILS.md (Known bugs in the front end) -- read 2026-12-21.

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

<!-- relearn:generated v0.9.0 sha256=e7be1c9d75aab26bc977bd99dd8ab6fd9c9982ed6fb025cb3314afb30ad8bd79 rules=R:a-clause-is-antt-not-rust,R:a-fact-crosses-a-call-only-if-stated,R:a-foreign-contract-is-an-axiom,R:a-name-in-a-clause-pattern-binds,R:a-proof-never-weakens-the-claim,R:a-rattle-name-is-copied-not-guessed,R:a-rattle-panic-runs-no-destructor,R:a-value-is-linear-until-it-is-drop,R:a-verdict-bounds-no-stack-or-time,R:a-verdict-is-of-the-sources-it-read,R:an-operator-is-an-obligation-not-a-check,R:break-the-body-to-test-the-contract,R:only-a-program-build-gives-a-verdict,R:proved-safe-is-not-proved-correct,R:rattle-is-a-research-preview,R:settle-the-design-before-proving,R:the-rust-dialect-is-not-rust -- DO NOT EDIT; regenerate with `relearn build` -->
