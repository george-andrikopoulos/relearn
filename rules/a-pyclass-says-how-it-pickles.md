+++
tag = "R:a-pyclass-says-how-it-pickles"
title = "Give a pyclass its module name and a way to be pickled"
error_class = "Handing Python users a `#[pyclass]` or an exception without a correct module path and without `__getnewargs__` or `__reduce__`, so that `copy`, `multiprocessing` and every process pool fail on it, or a worker's real error is replaced by a `PicklingError`"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-23"
origin = "codified"
source = "Commits safetensors fc64639; pydantic-core f499c73; polars 0a123e56e; rpds e1e9b24; delta-rs ea570609; opendal 73bbb8591; tokenizers ea0e39f -- read 2026-12-23"
status = { kind = "partial", by = "lint:binding-lint:pyclass-without-module + lint:binding-lint:pyclass-without-pickle + pack-test:extension::travels", uncovered = "a wrong module name or an unequal copy, for a class or exception that the test does not list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six projects had fixed it, and tokenizers had repaired a pickle that gave a wrong copy. In safetensors only the module path of the exception was wrong."
+++

A `#[pyclass]` cannot be pickled or copied until you say how, and it calls itself `builtins.Name` until you
name its module.

```rust
#[pyclass(module = "ext")]
struct Named { x: u32 }

#[pymethods]
impl Named {
    #[new]
    fn new(x: u32) -> Self { Named { x } }
    fn __getnewargs__(&self) -> (u32,) { (self.x,) }
}
```

Without either: `TypeError: cannot pickle 'builtins.Plain' object`, and `copy.copy` fails too. With
`__getnewargs__` and no `module`: `PicklingError`, `it's not found as builtins.Unnamed`.

* **Write `module = "..."` on every class**, with the path a user imports it from.
* **Give `create_exception!` the same path.** With a wrong one, a process pool raised
  `No module named 'wrong_name'` in the parent, and the worker's error was lost.
* **Add `__getnewargs__` when `#[new]` takes the state**, and `__reduce__` when it does not.
* **Pickle the source, not what was built from it.** tokenizers pickled a compiled form, and the copy
  encoded text in another way (ea0e39f).
* **If a class must not travel, say so** with a `__reduce__` that raises and names the reason.
* **Test it through Python**: `pickle.loads(pickle.dumps(x)) == x`, and `copy.copy(x)`, for every class and
  every exception.

Failure-mode check: **can this object, and each error it raises, come back from a process pool?**

Python's own exceptions are `[R:an-exception-survives-pickling]`.
