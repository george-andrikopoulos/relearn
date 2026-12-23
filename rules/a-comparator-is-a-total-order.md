+++
tag = "R:a-comparator-is-a-total-order"
title = "A comparator gives one consistent order, or the sort may panic"
error_class = "Sorting with partial_cmp and a fallback, with a key that changes during the sort, or with a hand-written order that contradicts itself, so that the result is silently out of order or the sort panics"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits hickory-dns dbbd8be3; vector 582fd3cfd; nushell 12f7273ab -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[std::cmp::PartialOrd::partial_cmp] + lint:clippy::derive_ord_xor_partial_ord + pack-property:held::testing::is_an_order", uncovered = "a hand-written `Ord` or closure that contradicts itself and has no property test", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three projects had fixed a panic from this. In Rust 1.96, of 1000 random lists that contained NaN, sort_by with a fallback of Equal panicked for 148 and returned 685 with the ordinary numbers out of order."
+++

Since Rust 1.81 the standard sort may panic when the comparison contradicts itself. More often it says
nothing and returns a list that is not sorted.

```rust
v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal)); // NaN "equals" everything: no order
v.sort_by(f64::total_cmp);                                     // one order, NaN included
let mut keyed: Vec<_> = v.into_iter().map(|s| (s.score_now(), s)).collect();   // each key computed once
keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
```

* **Do not sort by `to_bits()`.** It put -1.0 and -5.0 after 3.0.
* **Sort floats with `total_cmp`**, or refuse NaN when the value comes in and wrap it in a type that
  implements `Ord`.
* **Never read a clock, a counter or a lock inside a comparison.** hickory computed a decaying score there,
  and one server had two scores in one sort. Compute the keys first.
* **Derive `Ord`.** If you write it, compare the same fields in the same sequence on every path, with
  `a.x.cmp(&b.x).then_with(|| ...)`.
* **Let `PartialOrd` call `Ord`, and keep `Eq` in agreement.** A `BTreeMap` or a `BinaryHeap` with a
  contradictory order loses items without a panic.
* **Different kinds of value need a rank first.** nushell compared two records by their common columns, and
  three records could go round in a circle.
* **Test it with `proptest`**: for any three values, `a <= b` and `b <= c` must give `a <= c`.

Failure-mode check: **are there three values for which this says a < b, b < c and c < a, or "equal" twice
and "less" once?**

Rust and not only Rust: Java's sort throws "Comparison method violates its general contract!" for the same
reason. The type that keeps NaN out is `[R:parse-dont-validate]`.
