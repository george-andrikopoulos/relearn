---
name: domain-pyo3
description: "Engineering discipline for working in pyo3. Covers: a boundary crossing is not free; a panic never crosses into python; a pyclass borrow is checked at runtime; a pyclass holding python objects traverses them; a rust error maps to a python exception type; detach from the interpreter for long rust work; never block on a rust lock while attached; parse python input at the pyo3 boundary; ship type stubs with the extension; test the extension through python"
---

# domain: pyo3 rules

## Crossing the PyO3 boundary costs a call and a conversion: cross with batches, not elements [R:a-boundary-crossing-is-not-free]

> Written for the rust and python audiences.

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

## A panic in a PyO3 function is a bug, never an error path: return PyResult [R:a-panic-never-crosses-into-python]

> Written for the rust and python audiences.

> Written down from pyo3 0.30.1 API documentation, PanicException, https://docs.rs/pyo3/latest/pyo3/panic/struct.PanicException.html -- read 2026-12-12.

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

## A pyclass moves Rust's borrow check to runtime: keep borrows short, and prefer frozen [R:a-pyclass-borrow-is-checked-at-runtime]

> Written for the rust and python audiences.

> Written down from PyO3 user guide, Python classes and Free-threading, https://pyo3.rs/main/class.html and https://pyo3.rs/main/free-threading.html -- read 2026-12-12.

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

## A pyclass that holds Python objects implements __traverse__ and __clear__ [R:a-pyclass-holding-python-objects-traverses-them]

> Written for the rust and python audiences.

> Written down from PyO3 user guide, Garbage Collector Integration, https://pyo3.rs/main/class/protocols.html -- read 2026-12-12.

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
  has found one.
* **Prefer not to hold Python objects at all.** A struct that stores Rust data and receives
  callbacks as arguments per call creates no cycle. Hold a `Py<T>` when the lifetime genuinely
  needs it, and add both methods in the same change as the field.

Failure-mode check, for every `Py<T>` field: **if the object this points to refers back to the
struct, who finds the cycle?**

## Each Rust error variant maps to a named Python exception type, never to a message string [R:a-rust-error-maps-to-a-python-exception-type]

> Written for the rust and python audiences.

> Written down from PyO3 user guide, Python exceptions, https://pyo3.rs/main/exception.html -- read 2026-12-12.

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
* With `From<MyError> for PyErr` in place, `?` converts at the boundary: exposed functions
  return `PyResult<T>` while the core keeps returning `Result<T, MyError>` and never mentions
  Python (`[R:parse-python-input-at-the-pyo3-boundary]`).

Failure-mode check: **can a Python caller handle this failure differently from that one
without reading the message?**

## Rust work that touches no Python object runs detached from the interpreter [R:detach-from-the-interpreter-for-long-rust-work]

> Written for the rust and python audiences.

> Written down from pyo3 0.30.1 API documentation, Python::detach and Ungil, https://docs.rs/pyo3/latest/pyo3/marker/struct.Python.html; PyO3 user guide, Parallelism and Migration, https://pyo3.rs/main/parallelism.html -- read 2026-12-12; extended from commits pyo3 e93393c8; polars d426c89bf, read 2026-12-23.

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

## Never block on a Rust lock or one-time initialiser while attached to the interpreter [R:never-block-on-a-rust-lock-while-attached]

> Written for the rust and python audiences.

> Written down from PyO3 user guide, FAQ and Free-threading, https://pyo3.rs/main/faq.html and https://pyo3.rs/main/free-threading.html -- read 2026-12-12.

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

A free-threaded build removes the GIL but not attachment, and PyO3's free-threading guide gives
the same tools for the same cycle. There a wait inside the initialiser is harmless, and a garbage
collection is not: it stops every attached thread first. On 3.14t two threads hung for ever in a
`OnceLock` whose initialiser called `gc.collect()`.

clippy holds this rule in the binding crate: list `std::sync::Mutex::lock`, `OnceLock::get_or_init` and
`Once::call_once` under `disallowed-methods` in `clippy.toml`, and `LazyLock` under `disallowed-types`.

Failure-mode check, for every lock or lazy initialiser reachable from an exposed function:
**can the code holding it reach a Python call, and is anyone attached while waiting for it?**

## Python input is parsed into Rust domain types at the PyO3 signature, and the core never sees the interpreter [R:parse-python-input-at-the-pyo3-boundary]

> Written for the rust and python audiences.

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

## A compiled extension ships type stubs, and the stubs are checked against the built module [R:ship-type-stubs-with-the-extension]

> Written for the rust and python audiences.

> Written down from PyO3 user guide, Features (experimental-inspect), https://pyo3.rs/main/features.html -- read 2026-12-12.

A type checker cannot read a shared library. Without a stub, mypy reports the import once
(`import-untyped`), and pyright reports each name as unknown. The usual answer is to silence that, and
then every name in `mylib` is `Any`, which turns checking off for everything that flows from it
(`[R:a-type-hint-is-checked-or-it-is-a-comment]`). The Rust signatures are precise and the
Python side receives none of that precision.

* **Ship a `.pyi` stub named for the module and a `py.typed` marker (PEP 561) in the wheel**,
  laid out where the build backend packages them; maturin documents the layout for pure
  extension and mixed Rust/Python projects.
* **The stub states the Python view of each Rust signature**: `Option<T>` is `T | None`; a
  `PyResult<T>` return is `T`, with the exceptions named in the docstring because Python's types
  do not carry them; a `#[pyclass(frozen)]`'s attributes are read-only properties.
* **A hand-written stub is a second copy of the interface, and copies drift.** Hold it to the
  module mechanically: `python -m mypy.stubtest mylib` imports the built module and reports a name
  that is missing on either side and a parameter whose name or default differs. Run it in the gate after
  the build. **It does not compare types**, because the module does not state them: a stub that said
  `(s: int) -> list[str]` for a function from `str` to `u16` passed. Only a test that calls each function
  with the types in its stub finds that. PyO3's `experimental-inspect` feature embeds introspection data
  from which the `pyo3-introspection` crate can generate stubs; the guide calls it a first step, so treat a
  generated stub as a draft that `stubtest` still checks.
* **Type-check the extension's Python tests strictly**, so the stubs are exercised by real
  calls as well as compared with the module.

Failure-mode check: **if a Rust signature changes, what fails before a Python caller finds out
at runtime?**

## An extension is tested by importing the built module from Python, not only by cargo test [R:test-the-extension-through-python]

> Written for the rust and python audiences.

> Written down from PyO3 user guide, Building and distribution, FAQ, Features and Migration, https://pyo3.rs/main/building-and-distribution.html -- read 2026-12-12.

`[R:verify-through-production-path]`: the production path of an extension is `import mylib`
in a Python process, through a module built the way it will ship. `cargo test` exercises none
of the code PyO3 generates — argument extraction, the conversion of `Err` into an exception,
`#[pymodule]` registration — and none of the build configuration that produces the library
Python loads.

* **Two layers, two runners.** The Python-free core
  (`[R:parse-python-input-at-the-pyo3-boundary]`) is tested with `cargo test` and property
  tests, with no interpreter. The binding is tested with pytest against the built module —
  `maturin develop`, or the built wheel installed — calling every exposed function, including
  with wrong types and out-of-range values, and asserting the exception *type*
  (`[R:a-rust-error-maps-to-a-python-exception-type]`).
* **Test the artefact you ship.** For a release, build the wheel as the release builds it,
  install it into a clean virtual environment, and run the Python suite there. A module that
  imports from the build tree can still fail from the wheel: a module name that does not match
  `#[pymodule]`, an interpreter version the wheel was not built for, a stub left out.
* **The `extension-module` feature breaks `cargo test` linking**: it stops the binary linking
  to `libpython`, so a test binary fails on undefined Python symbols, as PyO3's FAQ describes.
  Current PyO3 deprecates the feature — maturin 1.9.4 or later, and setuptools-rust 1.12 or
  later, set `PYO3_BUILD_EXTENSION_MODULE` for the build instead — so remove it rather than
  working around the link error.
* **An upgrade to PyO3 0.28 changes a claim the module makes.** From 0.28 a module is treated
  as safe for free-threaded Python unless it declares `#[pymodule(gil_used = true)]`. Run the
  Python suite on a free-threaded interpreter, or declare `gil_used = true` until it has been.

Failure-mode check: **which line of PyO3-generated code did my tests execute — and did they
import the module the way a user will?**

<!-- relearn:generated v0.1.0 sha256=8580895a3948a8c8236eb4003bb1d205ffc06bbb013cd91f9aee89539599cb43 rules=R:a-boundary-crossing-is-not-free,R:a-panic-never-crosses-into-python,R:a-pyclass-borrow-is-checked-at-runtime,R:a-pyclass-holding-python-objects-traverses-them,R:a-rust-error-maps-to-a-python-exception-type,R:detach-from-the-interpreter-for-long-rust-work,R:never-block-on-a-rust-lock-while-attached,R:parse-python-input-at-the-pyo3-boundary,R:ship-type-stubs-with-the-extension,R:test-the-extension-through-python -- DO NOT EDIT; regenerate with `relearn build` -->
