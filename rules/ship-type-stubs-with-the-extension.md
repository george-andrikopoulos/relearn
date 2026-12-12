+++
tag = "R:ship-type-stubs-with-the-extension"
title = "A compiled extension ships type stubs, and the stubs are checked against the built module"
error_class = "Publishing a PyO3 module without a `.pyi` stub and a `py.typed` marker, so every Python type checker sees the module as untyped and every value from it as `Any` -- switching checking off for all the Python code that consumes it -- or shipping stubs written once by hand that drift from the Rust signatures, so the checker approves calls the extension rejects at runtime"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "PyO3 user guide, Features (experimental-inspect), https://pyo3.rs/main/features.html -- read 2026-12-12"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. The Rust side of an extension is the most precisely typed code in the program and, to the Python code calling it, the least: a type checker cannot read a shared library, so without a stub the boundary is where Python's type discipline silently ends."
+++

A type checker cannot read a shared library. Without a stub, every name in `mylib` has the type
`Any`, and an `Any` turns checking off for everything that flows from it
(`[R:a-type-hint-is-checked-or-it-is-a-comment]`). The Rust signatures are precise and the
Python side receives none of that precision.

* **Ship a `.pyi` stub named for the module and a `py.typed` marker (PEP 561) in the wheel**,
  laid out where the build backend packages them; maturin documents the layout for pure
  extension and mixed Rust/Python projects.
* **The stub states the Python view of each Rust signature**: `Option<T>` is `T | None`; a
  `PyResult<T>` return is `T`, with the exceptions named in the docstring because Python's types
  do not carry them; a `#[pyclass(frozen)]`'s attributes are read-only properties.
* **A hand-written stub is a second copy of the interface, and copies drift.** Hold it to the
  module mechanically: `python -m mypy.stubtest mylib` imports the built module and reports
  every stub entry that disagrees with what it actually exposes — run it in the gate after the
  build. PyO3's `experimental-inspect` feature embeds introspection data from which the
  `pyo3-introspection` crate can generate stubs; the guide calls it a first step, so treat a
  generated stub as a draft that `stubtest` still checks.
* **Type-check the extension's Python tests strictly**, so the stubs are exercised by real
  calls as well as compared with the module.

Failure-mode check: **if a Rust signature changes, what fails before a Python caller finds out
at runtime?**
