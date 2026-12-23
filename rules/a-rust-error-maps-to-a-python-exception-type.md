+++
tag = "R:a-rust-error-maps-to-a-python-exception-type"
title = "Each Rust error variant maps to a named Python exception type, never to a message string"
error_class = "Converting every Rust error at the PyO3 boundary into one generic exception -- `PyRuntimeError::new_err(e.to_string())`, a `PyValueError` with a formatted message -- so the Python caller can tell failures apart only by parsing message text, a rewording breaks every handler that matched on it, and the typed error enum the Rust side was designed around stops at the boundary"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "PyO3 user guide, Python exceptions, https://pyo3.rs/main/exception.html -- read 2026-12-12; extended from commits vortex b34597ed6; polars cf06354f5; pydantic-core 1a17d42, read 2026-12-23"
status = { kind = "partial", by = "lint:binding-lint:error-as-text + lint:binding-lint:variants-share-an-exception + compiler:E0004", uncovered = "a sentence as the only content of KeyError, TypeError or another named exception", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. Both disciplines this corpus carries insist that a failure is a type with fields -- an error enum in Rust, an exception hierarchy in Python -- and the boundary between them is the one place the shortest code throws both away, because `to_string()` compiles and a string is accepted everywhere."
+++

The Rust side carries its failures as an enum with fields (`[R:errors-name-what-failed]`); the
Python side should receive the same distinctions as exception types
(`[R:catch-only-what-you-can-handle]`). Flattening one into a string at the boundary throws
away exactly the information both disciplines were built to keep.

```rust
create_exception!(mylib, MyLibError, PyException);
create_exception!(mylib, PortOutOfRange, MyLibError);

impl From<ConfigError> for PyErr {
    fn from(e: ConfigError) -> PyErr {
        match e {
            ConfigError::PortOutOfRange { port } => PortOutOfRange::new_err(port),
            ConfigError::Io(err) => err.into(),
        }
    }
}
```

* **One base exception per module**, created with `create_exception!` and added to the
  module, so a caller can catch everything the library raises with one `except` and nothing
  else.
* **A subclass per condition the caller can act on**, mirroring the enum's variants. The
  `match` in the `From` impl is exhaustive, so a variant added later does not compile until it
  is mapped: the conversion stays complete by construction
  (`[R:make-illegal-states-unrepresentable]`).
* **Built-in types where the meaning is built in**: a wrong argument type is `TypeError`, a
  value out of range `ValueError` or a subclass of it, an I/O failure the `OSError` family —
  PyO3 already converts `std::io::Error` that way.
* **Carry the values, not only a sentence.** The argument to `new_err` becomes the
  exception's `args`; put the offending value there, so Python can read it without parsing.
* **An exception from a Python callback goes back as it came.** Give the enum a variant that holds the
  `PyErr`. After `PyRuntimeError::new_err(e.to_string())` a `KeyboardInterrupt` raised in the callback was an
  ordinary `RuntimeError` that `except Exception` caught. To add context, make a new error and call
  `set_cause(py, Some(e))`: the `ZeroDivisionError` was then its `__cause__`.
* With `From<MyError> for PyErr` in place, `?` converts at the boundary: exposed functions
  return `PyResult<T>` while the core keeps returning `Result<T, MyError>` and never mentions
  Python (`[R:parse-python-input-at-the-pyo3-boundary]`).

Failure-mode check: **can a Python caller handle this failure differently from that one
without reading the message?**
