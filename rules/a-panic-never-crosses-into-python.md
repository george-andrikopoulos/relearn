+++
tag = "R:a-panic-never-crosses-into-python"
title = "A panic in a PyO3 function is a bug, never an error path: return PyResult"
error_class = "Letting Rust code called from Python panic on bad input or a failed operation -- `unwrap`, `expect`, indexing, an overflow in a debug build -- on the belief that Python will see an ordinary exception, when PyO3 raises `PanicException`, which derives from BaseException, so the calling code's `except Exception` does not catch it and a recoverable condition such as a malformed argument takes down the worker or the interpreter"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "pyo3 0.30.1 API documentation, PanicException, https://docs.rs/pyo3/latest/pyo3/panic/struct.PanicException.html -- read 2026-12-12; extended from commits pydantic-core ea443ba; rpds cfdf53b, read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::unwrap_used + lint:clippy::indexing_slicing + pack-property:extension::never_panics", uncovered = "a panic inside a crate or std that the generated values did not reach", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 as the first of the PyO3 set, the same day `domain-python` was created, because the corpus now carried a Rust and a Python discipline and nothing for the boundary between them. Homed `domain=pyo3` rather than in either language: every error class in the set needs both runtimes, and homing it in `domain-rust` would load the boundary rules on every `.rs` read in projects that never touch Python. `pyo3` is not a language and has no glob, so the home is OnRequest, reached by its skill description or by a project charter naming the skill. This rule leads because the boundary changes what a panic costs: in a Rust binary it ends a thread with a message; across PyO3 it becomes an exception deliberately placed outside the hierarchy Python code catches."
+++

PyO3 catches a panic at the boundary and raises `pyo3_runtime.PanicException`. Its
documentation says why it is shaped that way: like `SystemExit`, it derives from
`BaseException` "so that it will typically propagate all the way through the stack and cause
the Python interpreter to exit". That is the right design for a bug and the wrong one for
input. The Python caller's `except Exception` — the boundary handler in a web worker, a task
runner, a notebook cell — does not catch it, and Python code that catches `BaseException` to
survive it also catches `KeyboardInterrupt` and cancellation
(`[R:catch-only-what-you-can-handle]`).

So every function exposed with `#[pyfunction]` or `#[pymethods]` that can fail returns
`PyResult<T>`, and every condition a caller can cause is an `Err`, never a panic:

```rust
#[pyfunction]
fn parse_port(s: &str) -> PyResult<u16> {
    s.parse::<u16>()
        .map_err(|_| PortError::new_err(format!("not a port: {s}")))
}
```

* **`unwrap` or `expect` on anything derived from the arguments is a panic the caller
  controls** — `[R:no-unwrap-in-production]`, at a higher price. Indexing with a
  caller-supplied index, narrowing a Python int, arithmetic that overflows in a debug build:
  each needs the checked form and a `?`.
* **A loop over a `PyDict` panics when Python code changes its size.** A callback that inserted a key gave
  `PanicException: dictionary changed size during iteration`. Loop over a copy of the items if anything in the
  body can run Python (pydantic-core ea443ba). A user's `__eq__` can raise as well (rpds cfdf53b).
* **A panic that remains states that the state is impossible**, and its `expect` message
  names the invariant, because that text is all the Python traceback will carry.
* **Do not wrap the body in `catch_unwind` to convert the panic.** That turns a bug into an
  error path and hides it; fix the code that panicked. And if the profile sets
  `panic = "abort"`, there is no `PanicException` at all: the interpreter process dies.

* **Let clippy hold it in the binding crate**: deny `unwrap_used`, `expect_used`, `panic`,
  `indexing_slicing` and `arithmetic_side_effects`. A panic inside a crate you call stays possible. A
  property test that passes arbitrary values and catches only `Exception` finds that one.

Failure-mode check, for every exposed function: **which argument values make this panic, and
what does a Python `except Exception` around the call see?**
