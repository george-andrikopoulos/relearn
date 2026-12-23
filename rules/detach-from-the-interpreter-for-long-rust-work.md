+++
tag = "R:detach-from-the-interpreter-for-long-rust-work"
title = "Rust work that touches no Python object runs detached from the interpreter"
error_class = "Running a long computation or blocking I/O in an exposed Rust function while still attached to the interpreter -- holding the GIL -- so every other Python thread stops for its duration and an extension meant to add parallelism serialises the program; or detaching around code that still needs Python objects and defeating the closure's bound to make it compile"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "pyo3 0.30.1 API documentation, Python::detach and Ungil, https://docs.rs/pyo3/latest/pyo3/marker/struct.Python.html; PyO3 user guide, Parallelism and Migration, https://pyo3.rs/main/parallelism.html -- read 2026-12-12; extended from commits pyo3 e93393c8; polars d426c89bf, read 2026-12-23"
status = { kind = "partial", by = "lint:binding-lint:core-call-while-attached + compiler:E0277 + pack-test:extension::longest_pause", uncovered = "a long loop written in the binding crate, in a call that the pause test does not list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. Escaping the GIL is one of the main reasons to move work into Rust, and the escape is not automatic: a Rust function runs attached unless it says otherwise, so the extension inherits the very serialisation it was written to avoid."
+++

A function called from Python runs attached to the interpreter. On a GIL-enabled build it
holds the GIL, and no other Python thread runs until it returns. Pure-Python threads already
serialise on the GIL (`[R:the-gil-is-not-a-lock]`); moving the work into Rust escapes that only
when the function says so:

```rust
#[pyfunction]
fn checksum(py: Python<'_>, data: Vec<u8>) -> u64 {
    py.detach(move || crc64(&data))   // other Python threads run meanwhile
}
```

`Python::detach` — `allow_threads` before PyO3 0.26, when `with_gil` also became
`Python::attach` — releases the interpreter for the closure and re-attaches on return.

* **Detach for anything long**: CPU work beyond a small fraction of a millisecond, blocking
  file or network I/O, waiting on a channel or a lock
  (`[R:never-block-on-a-rust-lock-while-attached]`).
* **Extract first, detach, convert back after.** Inside the closure there are no Python
  objects. The closure and its result must be `Ungil`, which on stable Rust is the `Send` auto
  trait — imprecise by PyO3's own documentation, and tightened by its `nightly` feature. Design
  for the intent rather than the check: owned Rust data in, owned Rust data out.
* **A thread that outlives the call must not attach while Python is shutting down.** Use
  `Python::try_attach` in background threads and destructors, and drop the work when it returns `None`.
  PyO3 panics on `attach` then (e93393c8), and polars had to stop doing it (d426c89bf).
* **Do not defeat the bound.** Wrapping a Python reference to smuggle it into the closure —
  the documentation notes that a `SendWrapper` slips past the stable check — touches
  interpreter state while detached, which is undefined behaviour waiting for a second thread.

Failure-mode check, for every exposed function: **while this runs, can any other Python thread
make progress — and if not, was that decided?**
