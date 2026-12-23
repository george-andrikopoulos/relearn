+++
tag = "R:a-pyclass-borrow-is-checked-at-runtime"
title = "A pyclass moves Rust's borrow check to runtime: keep borrows short, and prefer frozen"
error_class = "Holding a `PyRefMut` or a `&mut self` method's borrow across a call back into Python, or sharing a mutable `#[pyclass]` between Python threads, on the belief that Rust's borrow checker still guards it -- when PyO3 checks these borrows at runtime like a RefCell, so the conflict that would have been a compile error is a `RuntimeError: Already borrowed`, or a panic, in production, on the path where a callback or a second thread touches the same object"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "PyO3 user guide, Python classes and Free-threading, https://pyo3.rs/main/class.html and https://pyo3.rs/main/free-threading.html -- read 2026-12-12"
status = { kind = "graduated", to = "lint:binding-lint:pyclass-not-frozen", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. A Rust author reads `&mut self` as a guarantee the compiler has already proved; on a pyclass it is a runtime check, because Python may hold any number of references to the object, and the proof the author relies on was never made."
+++

Python can hold any number of references to a `#[pyclass]` instance, so PyO3 cannot prove
exclusivity at compile time. It checks borrows at runtime, "using a scheme very similar to
`std::cell::RefCell<T>`": a `&mut self` method holds an exclusive borrow for its duration, and
any other borrow of the same object meanwhile fails. Python sees
`RuntimeError: Already mutably borrowed` when it reads, and `Already borrowed` when it calls another
`&mut self` method; on some paths PyO3 panics instead.

```rust
#[pymethods]
impl Pipeline {
    fn run(&mut self, py: Python<'_>, on_step: Py<PyAny>) -> PyResult<()> {
        for step in &mut self.steps {
            step.advance();
            on_step.call0(py)?;   // callback reads pipeline.status: Already mutably borrowed
        }
        Ok(())
    }
}
```

* **`#[pyclass(frozen)]` is the default for anything that can be frozen.** It forbids mutable
  borrows and removes the borrow-flag overhead, and a frozen `Sync` class can be read through
  `Py::get` without attaching. This is `[R:a-value-type-is-frozen-and-validated]` on the Rust
  side of the boundary.
* **Where state must change, narrow the mutation**: a frozen class with interior mutability —
  a `Mutex` or atomics — around exactly the fields that change, so the exclusive section is
  visible in the code and as short as the lock.
* **Never hold a mutable borrow across a call into Python** — a callback, a Python `__eq__` on
  a key, iteration over a Python object. Copy out what the call needs, release the borrow,
  call, then borrow again.
* **Free-threaded Python makes the conflict reachable from plain threads.** PyO3's
  free-threading guide warns of more opportunities to trigger these errors without a GIL; since
  0.23 a `#[pyclass]` must be `Sync`, and a mutable one shared across threads needs explicit
  locking. Four threads that called one short `&mut self` method 800,000 times got no error on 3.14, and
  31,889 on 3.14t. With the GIL it still happens if the method detaches while it holds the borrow.

Failure-mode check, for every `&mut self` method and `PyRefMut`: **what Python code can run
while this borrow is held, and can that code reach this object?**
