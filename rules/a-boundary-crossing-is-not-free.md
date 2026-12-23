+++
tag = "R:a-boundary-crossing-is-not-free"
title = "Crossing the PyO3 boundary costs a call and a conversion: cross with batches, not elements"
error_class = "Calling a Rust function once per element from a Python loop, or passing large lists, dicts and strings that PyO3 converts by copying on every call -- so the per-call overhead and the conversions dominate, the extension is no faster than the Python it replaced, and the benchmark that justified it measured the Rust kernel without the crossing"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:typed:native-call-per-element + lint:binding-lint:copied-buffer", uncovered = "a crossing that copies strings, dicts or a returned list, and whether the call was measured from Python", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. An extension module is usually written for speed, and the speed is measured where it is easiest to measure -- inside Rust -- so the cost that decides the result, paid at every crossing, is the one the justifying number leaves out."
+++

An extension is fast where Rust runs for a long time per crossing. Every call pays for
argument parsing, for converting each argument, and for converting the result — and the
conversions are copies. Extracting a `Vec<f64>` from a list visits and converts every element;
a `String` from a `str` copies the bytes; returning a `Vec<T>` builds a new list of new Python
objects.

```python
total = sum(rust_score(x) for x in items)   # N crossings, N conversions
total = rust_score_all(items)               # one crossing; the loop runs in Rust
```

* **Move the loop across the boundary, not the loop body.** The exposed function takes the
  collection and iterates in Rust.
* **Share numeric buffers instead of copying them.** Accept a NumPy array through the `numpy`
  crate's read-only array view, or a buffer object, and read it in place; a `Vec<f64>`
  parameter copies the array on every call.
* **Keep long-lived state on the Rust side.** A `#[pyclass]` holding a parsed index or model,
  built once, answers queries that cross with small arguments; a free function re-sent the
  whole dataset converts it every time.
* **Measure end to end, through Python**: the call as Python makes it, at realistic sizes,
  against the pure-Python or NumPy baseline. A `cargo bench` of the kernel omits the cost this
  rule is about (`[R:a-measurement-matches-the-regime-it-reports]`).

Failure-mode check: **per crossing, how much work runs in Rust compared with what is converted
on the way in and on the way out?**
