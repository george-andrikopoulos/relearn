+++
tag = "R:test-the-extension-through-python"
title = "An extension is tested by importing the built module from Python, not only by cargo test"
error_class = "Treating `cargo test` on the core as verification of a PyO3 extension when the code Python runs is the built module, with its own build configuration, argument conversion, exception mapping and module registration -- so a function missing from the module, an argument that will not convert, an exception of the wrong type or a module that fails to import is found by the first user rather than by the gate; or fighting `cargo test` link failures caused by building the test binary as an extension module"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-12"
origin = "codified"
source = "PyO3 user guide, Building and distribution, FAQ, Features and Migration, https://pyo3.rs/main/building-and-distribution.html -- read 2026-12-12"
status = { kind = "partial", by = "pack-test:extension::Calls + pack-test:extension::is_installed + lint:binding-lint:not-exported", uncovered = "whether a test asserts the result and the exception type of each call", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the PyO3 set. The global rule on verifying through the production path names a stand-in channel; for an extension the stand-in is the Rust test harness, which executes none of the code PyO3 generates and none of the configuration that produces the importable library."
+++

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
