+++
tag = "R:never-block-on-a-rust-lock-while-attached"
title = "Never wait for a Rust lock, an initialiser or a worker thread while attached to the interpreter"
error_class = "Acquiring a `Mutex`, waiting on a `OnceLock`, `LazyLock`, `lazy_static` or `once_cell` initialiser, or joining a thread while attached to the Python interpreter, when the thread holding that lock or running that initialiser must re-attach to finish -- so the two threads wait on each other: a deadlock that appears only under concurrency, typically when an initialiser imports a Python module"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "PyO3 user guide, FAQ and Free-threading, https://pyo3.rs/main/faq.html and https://pyo3.rs/main/free-threading.html -- read 2026-12-12; extended from commits qiskit 2440bbb99, a58029e23; Daft 10f1596c5; polars bace552ec, fd4ddde70, 32e7ee9f9, 9398fe91b; obstore 62f8487; vortex cca42a9d3; safetensors 5161af8, read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[std::sync::Mutex::lock] + lint:clippy::disallowed_types[std::sync::LazyLock]", uncovered = "a wait inside another crate, and a for loop over a channel", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. PyO3's FAQ carries this exact cycle as a named entry for four of the most common Rust lazy-initialisation types, which is the sign of an error class rather than an edge case: the idiomatic Rust way to initialise a global once is the one that deadlocks here."
+++

Two locks, two threads, opposite order — the classic deadlock, with the interpreter as one of
the locks. Thread A is attached and takes a Rust lock, or starts a `OnceLock` initialiser.
Inside it calls something that detaches — `Python::import` does — and then needs to
re-attach. Meanwhile thread B attached and is now blocked on A's lock while attached. A cannot
re-attach; B cannot proceed. PyO3's FAQ describes this cycle for `std::sync::OnceLock`,
`LazyLock`, `lazy_static` and `once_cell`.

The interpreter is a lock in a lock hierarchy, and the remedy is ordering:

* **One-time initialisation of anything touching Python uses `PyOnceLock`** (which replaced
  `GILOnceCell` in PyO3 0.26), or `OnceLockExt::get_or_init_py_attached` and
  `OnceExt::call_once_py_attached` for the std types. They detach while waiting, so the
  initialising thread can re-attach.
* **A `Mutex` that may be held while Python code runs is locked with
  `MutexExt::lock_py_attached`**, which detaches while blocked. A plain `lock()` while attached
  is safe only if nothing under the lock can ever reach Python — a claim to write beside it,
  because a later edit will break it silently.
* **Better: hold Rust locks only around Rust work.** Detach first
  (`[R:detach-from-the-interpreter-for-long-rust-work]`), lock, compute, unlock, re-attach. The
  interpreter and the lock are then never held together, and the order question disappears.

Waiting for a pool is the same wait, and it was the fault found most often in the PyO3 projects read
(qiskit, Daft, polars, obstore, vortex). The workers need the interpreter, and the caller keeps it:

```rust
// hangs for ever: the caller is attached while the workers try to attach
(0..n).into_par_iter().map(|i| Python::attach(|py| f.call1(py, (i,)))).collect()

// works: detach around the whole parallel part
py.detach(|| (0..n).into_par_iter().map(|i| Python::attach(|py| f.call1(py, (i,)))).collect())
```

* **Detach around every `par_iter`, `block_on`, `join` and `recv`** whose work can reach Python, also through
  a callback or a logger. This hung with rayon on Python 3.14.4 and pyo3 0.30.1.

A free-threaded build removes the GIL but not attachment, and PyO3's free-threading guide gives
the same tools for the same cycle. There a wait inside the initialiser is harmless, and a garbage
collection is not: it stops every attached thread first. On 3.14t two threads hung for ever in a
`OnceLock` whose initialiser called `gc.collect()`.

clippy holds this rule in the binding crate: list `std::sync::Mutex::lock`, `RwLock::read` and `write`,
`OnceLock::get_or_init`, `Once::call_once`, `Condvar::wait`, `mpsc::Receiver::recv` and `JoinHandle::join`
under `disallowed-methods` in `clippy.toml`, and `LazyLock` under `disallowed-types`.

Failure-mode check, for every lock or lazy initialiser reachable from an exposed function:
**can the code holding it reach a Python call, and is anyone attached while waiting for it?**
