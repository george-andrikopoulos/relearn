+++
tag = "R:a-with-block-owns-the-resource"
title = "A resource is acquired in a with statement, never left for the garbage collector to close"
error_class = "Opening a file, socket, lock, database connection or temporary directory without a `with` block, relying on an explicit `close()` after the work or on reference counting to close it when the name goes out of scope -- so an exception skips the close, a resource held by a generator or a reference cycle stays open until a collection that may never come, and code that releases promptly on CPython leaks on another implementation or once a traceback keeps the frame alive"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits psycopg b5361932 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:typed:resource-without-with + lint:typed:acquired-outside-with + lint:typed:resource-across-yield", uncovered = "a class of your own that has close() and no __exit__", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. It needs its own rule beside the Java one because CPython's reference counting makes the missing `with` work almost every time -- the file is closed the moment its last name goes -- so the leak arrives only through a traceback, a cycle or another interpreter, which is to say under the conditions that are hardest to reproduce."
+++

Acquire every resource in a `with` header. The context manager's `__exit__` runs on every
exit — return, exception, `break` — and that is the only release Python promises promptly.

```python
with open(path, encoding="utf-8") as f, lock:
    data = f.read()
```

The habit to refuse is leaning on CPython's reference counting. `open(path).read()` usually
closes the file at once on CPython, because the refcount drops to zero. "Usually" excludes a
traceback that keeps the frame alive, a reference cycle, every other implementation, and the
`ResourceWarning: unclosed file` that a test run with warnings as errors turns into a
failure. It is a behaviour of an implementation, not a guarantee of the language.

Three cases where a plain `with` is not enough and the discipline still applies:

* **A resource whose lifetime is an object's**, not a block — a client, a pool. The owning
  class implements `__enter__`/`__exit__`, or is built with `contextlib.contextmanager`, and
  the discipline moves up a level: the caller holds *it* in a `with`. `__del__` is not a
  substitute; it runs late or never, and an exception inside it is printed and discarded.
* **A variable number of resources** — open N files. `contextlib.ExitStack` registers each as
  it is acquired and releases all of them, in reverse, if a later acquisition fails.
* **A generator that holds a resource across `yield`.** Its `finally` runs only when the
  generator is exhausted, closed or collected, so a consumer that stops early leaves the
  resource open until then. Close the generator explicitly (`contextlib.closing`), or
  move the resource's `with` out so it encloses the whole iteration instead of living inside
  the generator. An async generator is closed even later:
  `[R:close-an-async-generator-with-aclosing]`.

ruff's `SIM115` flags an `open` outside `with`, but not a socket, a `TemporaryDirectory` or
`lock.acquire()`. `ResourceWarning` finds the first two in a test run, if pytest has
`filterwarnings = ["error"]`.
`-W error::ResourceWarning` alone prints the warning and passes.

Failure-mode check, for every resource: **if the next line raises, which construct releases
this?** If the answer is the garbage collector, nothing does on a schedule anyone controls.
