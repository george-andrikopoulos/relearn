+++
tag = "R:a-pyclass-holding-python-objects-traverses-them"
title = "A pyclass that holds Python objects implements __traverse__ and __clear__"
error_class = "Storing `Py<T>` fields -- callbacks, parent links, cached Python objects -- in a `#[pyclass]` without telling Python's cycle collector about them, so a reference cycle that runs through the Rust struct, such as a registered callback that refers back to the object holding it, is invisible to the collector and never freed: the memory, and anything the objects hold open, leaks for the life of the process"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "PyO3 user guide, Garbage Collector Integration, https://pyo3.rs/main/class/protocols.html -- read 2026-12-12"
status = { kind = "partial", by = "lint:binding-lint:python-field-untraversed + pack-test:extension::is_collected", uncovered = "a field whose type is in another crate, in a class that the test does not list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. In Rust a struct owning its fields is the whole memory story; in a pyclass, a `Py<T>` field is also a strong reference inside a garbage-collected graph, and a Rust author has no reason to expect that ownership needs announcing to anyone."
+++

CPython frees most objects by reference counting and finds the rest — cycles — with a
collector that walks the references each container reports. A `#[pyclass]` reports nothing
unless it says what it holds. A `Py<PyAny>` field is an owned strong reference the walk cannot
see, so a cycle through it is never found and never broken.

The cycle is easy to make by accident: an object stores a Python callback, and the callback is
a bound method or closure that refers back to the object.

```rust
#[pyclass]
struct Emitter { handlers: Vec<Py<PyAny>> }

#[pymethods]
impl Emitter {
    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        for h in &self.handlers {
            visit.call(h)?;
        }
        Ok(())
    }

    fn __clear__(&mut self) {
        self.handlers.clear();
    }
}
```

* **`__traverse__` visits every Python reference the struct owns**, inside `Option`, `Vec` and
  maps too, and does nothing else: it only calls `visit.call`. It must not run Python code or
  create Python objects, and PyO3 panics if it tries to attach to the interpreter there.
* **`__clear__` drops those references**, which is how the collector breaks a cycle once it
  has found one. A `frozen` class (`[R:a-pyclass-borrow-is-checked-at-runtime]`) takes `&self` there: keep the
  references in a `Mutex`, use `try_lock` in both methods, and drop them after the lock is free.
* **Prefer not to hold Python objects at all.** A struct that stores Rust data and receives
  callbacks as arguments per call creates no cycle. Hold a `Py<T>` when the lifetime genuinely
  needs it, and add both methods in the same change as the field.

Failure-mode check, for every `Py<T>` field: **if the object this points to refers back to the
struct, who finds the cycle?**
