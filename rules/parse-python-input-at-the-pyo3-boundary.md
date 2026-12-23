+++
tag = "R:parse-python-input-at-the-pyo3-boundary"
title = "Python input is parsed into Rust domain types at the PyO3 signature, and the core never sees the interpreter"
error_class = "Accepting `Bound<PyAny>`, `PyDict` or raw primitives in exposed functions and pulling fields out and checking them deep inside the Rust code -- so validation is scattered and repeated, the core depends on the interpreter and cannot be tested or reused without it, and a caller passing the wrong shape gets a failure from the middle of the computation instead of an exception at the call"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:binding-lint:untyped-argument + lint:binding-lint:sentinel-default + lint:binding-lint:core-knows-python", uncovered = "a raw number or text that the body checks, where a domain type belongs", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. Parse-don't-validate needs a perimeter, and in an extension module the perimeter is drawn by the binding layer or not at all: PyO3 makes it easy to pass the interpreter's types inward, and every function that accepts them becomes a place where validation must be repeated and a place that cannot run without Python."
+++

`[R:parse-dont-validate]` has its perimeter at the `#[pyfunction]` signature. PyO3 converts
each argument with `FromPyObject` before the body runs and raises `TypeError` when conversion fails,
with the argument's name in the exception's notes (0.30: `while processing 'port'`),
so a signature written in precise types is a parser the caller meets first. The body finishes the job by
turning those values into domain types, once.

```rust
#[pyfunction]
#[pyo3(signature = (name, port=None))]
fn schedule(name: &str, port: Option<u16>) -> PyResult<u64> {
    let job = Job::new(JobName::parse(name)?, port.map(Port::try_from).transpose()?);
    Ok(core::schedule(job)?.get())          // errors convert through From<_> for PyErr
}
```

* **Two layers.** A thin binding module — the `#[pyfunction]`s, conversions and exception
  mapping — over a core crate or module that never imports `pyo3`. The core is tested by
  the Rust test harness with no interpreter; the binding through Python
  (`[R:test-the-extension-through-python]`). `PyAny` never crosses into the core.
* **The narrowest Rust type is already a parse.** A `u16` argument refuses 70000 with
  `OverflowError`; `&str` refuses `bytes`. Where the error should name the domain rather than
  the bit width, take the wider type and range-check into the newtype
  (`[R:parse-wide-then-range-check]`).
* **A domain type used by many functions implements `FromPyObject` once**, or derives it, so
  every signature names the domain type and no body repeats the conversion.
* **Optional arguments are `Option<T>`** with a `#[pyo3(signature = ...)]` default of `None`
  — never a sentinel default such as `port=0` (`[R:no-sentinel-values]`).
* Accepting `Bound<'_, PyAny>` is justified when the function is genuinely polymorphic over
  Python types; it then tries each accepted type once, at the top, and refuses the rest with a
  `TypeError`.

Failure-mode check: **where is the first line that refuses an ill-typed or out-of-range
argument — and does the core crate depend on `pyo3`?**
