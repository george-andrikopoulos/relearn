+++
tag = "R:money-is-not-a-float"
title = "Money is an exact quantity, and no binary float holds one"
error_class = "Holding money or another exact-decimal amount in a binary float, or giving a money type division, so the amount drifts and a split with no exact answer silently gets one"
home = { kind = "global" }
created = "2026-09-20"
origin = "mined"
status = { kind = "partial", by = "gate:scripts/no-float-money.sh (pre-push and CI, both platforms) + type:house_types::Money + lint:clippy::disallowed_types[f64]", uncovered = "the founding decision itself, which is the incident this rule was mined from -- a greenfield build has no declaration yet for a scan to read; every language but Rust, where `double` and `float` fail identically; a monetary field the vocabulary does not name; the whole division half -- a money type exposing `Div`, and a rounding mode defaulted on a caller's behalf; a cross-currency addition, which needs the currency in the type and cannot be read from a field name; a fixed-point type with a binary radix, which the scan reads as clean while the rounding is merely relocated; and any line marked `// money-scan: measured`", date = "2026-09-21" }
incident = "2026-09-20. A greenfield low-latency financial application, generated from scratch with the full discipline loaded and with documentation that stated the domain. The model selected binary floating point for monetary fields. The documentation was adequate and the correct answer was available to it; the defect is not a missing input. Two things make this the interesting case rather than an ordinary wrong answer. First, float is the MODAL representation for money in the training corpus -- tutorials, sample matching engines, textbook trading code -- so this is a confident default reproduced, not an uncertain guess landing badly, and restating the correct answer more firmly in prose competes against a strong prior rather than against silence. Second, and structurally: in a greenfield build the model authors the type layer, so layer 1 of the hierarchy of controls has nothing to stand on, layers 2 and 3 cannot test types that do not yet exist, and the whole guarantee collapses to layer 4 -- the layer `[R:verify-the-glyph-exists]` already demonstrated does not hold, where a rule was read and then prescribed the exact defect it forbade. The corpus governs changes to a codebase; it was not holding the founding decision, because a founding decision has no prior artefact to check against."
published_incident = "A greenfield financial application was generated from scratch with a full type-design discipline loaded and with documentation that stated the domain. Binary floating point was selected for the monetary fields. The correct answer was available and the inputs were adequate, so this is not a case of missing context. Two things make it worth recording. First, float is the *modal* representation for money in the material such a model learns from — tutorials, sample matching engines, textbook trading code — so the output is a confident default faithfully reproduced rather than an uncertain guess landing badly, and a prose instruction restating the correct answer is competing against a strong prior rather than against silence. Second, and structurally: in a greenfield build the type layer is itself being authored, so a discipline whose strongest controls are types has nothing to stand on, tests cannot cover types that do not yet exist, and the entire guarantee falls back to written instruction — the weakest layer, and the one already shown elsewhere to fail while being read. A rules corpus governs changes to an existing codebase. It was not holding this decision, because a founding decision has no prior artefact to be checked against."
+++

Money is an exact decimal quantity. No binary floating-point type holds one, and a money type
does not expose division.

```rust
struct Price(f64);        // a newtype, and still wrong: 0.1 has no finite binary form
struct Price(Decimal);    // rust_decimal: exact, 128 bits, Copy, no allocation
```

* **Never store money in a binary float; use an exact type.** `0.1` has no finite binary
  expansion, so an `f64` holding an amount is wrong before any arithmetic happens. Every operation
  compounds the error. It stays invisible wherever anyone looks, and surfaces at reconciliation
  against a system that counted in integers. Nobody can attribute that discrepancy to a line of
  code.
* **Judge the representation by exactness, not by the size of the error.** A quantity that must
  agree exactly with another party's number needs a representation that can express that number.
* **Give the concept its own type, and give that type an exact representation.** `Price(f64)`
  satisfies `[R:newtype-liberally]` completely. That rule's own example, `Miles(f64)` beside
  `Kilometers(f64)`, has the same shape. A newtype stops two concepts being swapped. It says
  nothing about what is inside one of them.
* **Use a fixed-scale decimal type, or integer minor units with the scale declared once in the
  type.** Never re-derive the scale at a call site. In Rust that is `rust_decimal`: 128 bits,
  `Copy`, no allocation. It is usable on a latency-bounded path, so the usual excuse for `f64` does
  not apply. In Java it is `BigDecimal`, never `double`.
* **Reject a fixed-point type with a binary radix.** It moves the rounding without making the
  decimal quantity representable, and that is the defect.
* **Leave `Div` off the money type, and split through an allocation function.** £100 split three
  ways has no exact answer in currency. A flawless decimal type still cannot divide it, because the
  answer does not exist: the problem is allocation, not precision. A type that offers `Div` invites
  the caller to accept a quotient that quietly discards a penny. The function returns the parts,
  with the remainder distributed by a stated policy. The parts then sum to the original by
  construction. "Divided money and lost a penny" becomes unconstructible, not a review item that
  somebody might catch.
* **Pass the rounding mode as an explicit argument** at every site that needs one. A default
  rounding mode is a decision taken for a caller who never saw it.
* **Put the currency in the type.** `Money<GBP>` and `Money<USD>` are different types, and adding
  them does not compile. This costs nothing at runtime. It retires a class of production incident
  that review does not reliably catch: a cross-currency addition reads correctly in every line that
  contains it.
* **Start a financial project from types that already exist.** The fix that closes the class is a
  scaffolding crate that already contains `Money<C>`, `Price` and `Qty`, with an exact
  representation and no `Div`. The project then begins with the types present, and the
  representation is selected rather than invented. It is a starting point, not a check. It is the
  only move that works when the type layer is the thing being authored. It turns this rule from
  prose plus a net into a compile error.

A scan holds one half of this rule today. It reads the concept: an identifier in a monetary role
declared as `f32` or `f64`. It looks at three shapes: a field or parameter, the tuple newtype this
rule names, and a type alias that hides the representation. It runs on every push and in CI. It
carries its own probe in both directions, so a detector that has stopped detecting cannot report
a clean tree. It excuses a genuinely measured quantity by an explicit marker. A check that goes
red on the first honest false positive gets muted.

The scan cannot hold the half this rule was mined from. It reads Rust only. It reads a name, so a
monetary field called `x` is invisible to it. It says nothing about division, rounding or
currency mixing. Above all, it cannot see a decision that has not been written down yet. The
incident was a greenfield build, where the type layer is itself being authored. There, layers 1
to 3 of the hierarchy of controls have nothing to stand on. No types exist yet to make the state
unrepresentable, and no tests can cover types that do not exist. The scan is the interim, and
says so.

Failure-mode check: **is this quantity counted or measured?** Ask it before declaring any numeric
field. A counted quantity is never a float: money, shares, basis points, anything that must
reconcile exactly against another system. A measured one may be a float, and usually is best as one: a
latency, a temperature, a ratio, a rate. The question is about the quantity, not about the
precision you think you need.

`[R:newtype-liberally]` composes with this rule rather than overlapping it: a reader who has
applied that one has not applied this one.
