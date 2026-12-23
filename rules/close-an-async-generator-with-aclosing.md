+++
tag = "R:close-an-async-generator-with-aclosing"
title = "Leaving an async for early does not close the generator: hold it in aclosing"
error_class = "Using break, return or an exception to leave an async for over an async generator, so that its cleanup runs later, in another task, and a connection, a lock or a cursor stays held in between"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits django 9e06baf2e4; starlette ff5b4df; redis-py 4058635; psycopg b5361932 -- read 2026-12-23"
status = { kind = "partial", by = "lint:typed:async-generator-left-open + lint:typed:async-generator-hidden + pack-test:lib.runtime_guards", uncovered = "a generator that a library returns under the type AsyncIterator", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three projects had fixed it. In psycopg, with a plain generator, an abandoned connection generator kept the libpq connection open, because the exception's traceback still held it. The example ran on Python 3.12 and 3.14."
+++

`async for` never calls `aclose()`. When you leave the loop early, the event loop closes the generator
later, in a task of its own.

```python
async def rows(conn):
    try:
        for row in ("a", "b"):
            yield row
    finally:
        await release(conn)

async for row in rows(conn):                  # `return` here: the caller goes on,
    return row                                # and release() has not run yet

async with aclosing(rows(conn)) as it:        # contextlib, Python 3.10
    async for row in it:
        return row                            # release() has finished before the caller goes on
```

* **Put `aclosing` around every async generator you do not read to the end.** An exception in the loop body
  is also an early exit.
* **Do the same at each level.** Closing an outer generator does not close the one it reads with a plain
  `async for`. That one is again closed later.
* **Give the generator to the caller as a context manager** (`@asynccontextmanager`) where it owns a
  connection. Then nobody can forget.
* **Do not `yield` inside `asyncio.timeout()` or a `TaskGroup` in a generator.** The timeout cancels the
  consumer's own `await`, which ends in `CancelledError`, not `TimeoutError`. A `TaskGroup` ends with an
  error even under `aclosing`. ruff reports both as `ASYNC119`, which needs `preview = true`.
* **If the source may be any async iterable, test for `aclose` first**, as Django's `maybe_aclosing` does.
* **Annotate the return as `AsyncGenerator`**, not `AsyncIterator`: only the first has `aclose`, so a type
  checker accepts it in `aclosing`.
* **A plain generator with a `finally` needs `contextlib.closing`** if an exception can leave the loop. The
  traceback keeps the generator alive.
* **Test it**: leave the loop after the first item, and assert on the next line that the resource is back.

Failure-mode check: **if this loop ends after its first item, which line closes the generator?**

The general form is `[R:a-with-block-owns-the-resource]`. Why the traceback holds it is
`[R:a-kept-exception-keeps-its-frames]`.
