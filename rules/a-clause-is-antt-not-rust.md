+++
tag = "R:a-clause-is-antt-not-rust"
title = "Inside a clause's braces the language is AnTT: naturals stop at 0, division by 0 is 0, and a Bool is not a claim"
error_class = "Reading or writing the text of a `requires`, `ensures` or invariant with Rust's meaning -- `a - b` going negative or overflowing, `^` as xor, `x / 0` as impossible, `max(a, b)` as a call, a `bool` as a proposition, `xs` for what a reference points to -- so the clause fails to check for a reason unrelated to the code or, worse, checks and states something else"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (How clauses see values), rattle/docs/GUIDE.md (Contracts) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21"
status = { kind = "partial", by = "compiler:the prover + pack-detector:rattle_gate.py clauses", uncovered = "whether a well-typed clause means in AnTT what it seems to say in Rust", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The braces sit in the middle of a Rust-looking signature and hold a different language. Most mistakes are refused; truncated subtraction and total division are not, because they are well-typed statements about numbers nobody meant."
+++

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
