+++
tag = "R:a-rust-thread-pool-does-not-survive-a-fork"
title = "Check the process id before using a Rust thread pool or runtime from Python"
error_class = "Keeping a tokio runtime or a rayon pool in a static of an extension module, so that a Python process which forks after the first use leaves the child a pool with no threads, and the child's first call waits for ever"
home = { kind = "domain", name = "pyo3" }
applies_to = ["rust", "python"]
created = "2026-12-23"
origin = "codified"
source = "Commits tokenizers 04a7c15; opendal a0323fd9c; temporal sdk-python ceb70588; obstore 71e873a -- read 2026-12-23"
status = { kind = "partial", by = "type:process_owned::ProcessOwned + lint:binding-lint:static-thread-pool + pack-test:extension::child_answers", uncovered = "a pool that a dependency starts, in a call that the test does not list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. In tokenizers the child also found standard-library locks that nobody would ever release."
+++

A static runtime is copied by `fork`, and its threads are not. The child holds a pool that nobody serves.

```rust
static OWNER: OnceLock<u32> = OnceLock::new();

fn runtime() -> PyResult<&'static Runtime> {
    let owner = *OWNER.get_or_init(std::process::id);
    if owner != std::process::id() {
        return Err(PyRuntimeError::new_err(format!(
            "ext started its threads in process {owner}; use the spawn start method")));
    }
    Ok(&RT)                      // a LazyLock<Runtime>
}
```

Without the check, the child hung for ever once the parent had used the pool, with tokio and with rayon. If
the parent had not used it, the child worked. So a test that forks first finds nothing. This ran on Linux
with Python 3.14.4 and pyo3 0.30.1.

* **Compare the process id before each use**, and raise a Python exception that names the way out.
* **Raise, do not panic.** obstore's check panics, and `except Exception` does not catch that
  (`[R:a-panic-never-crosses-into-python]`).
* **If the child must work, give it a new pool** or do the work on the calling thread. tokenizers lets the
  child encode on one thread.
* **Reach every lock in the child with `try_lock`** when a worker of the parent may have held it.
* **Start nothing at import.** A pool made at import is lost to every child.
* **Test it with `multiprocessing.get_context("fork")`**, after one call in the parent, and with a time limit.
  Since Python 3.14 the default on Linux is `forkserver`, which hides the fault.

Failure-mode check: **if the parent has called this once and then forks, what does the child's first call do?**

The Python side is `[R:a-forked-child-has-locks-and-no-threads]`.
