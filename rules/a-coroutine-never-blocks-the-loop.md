+++
tag = "R:a-coroutine-never-blocks-the-loop"
title = "A coroutine never makes a blocking call, and every coroutine is awaited"
error_class = "Calling a blocking function inside `async def` -- `time.sleep`, a synchronous HTTP client, a synchronous database driver, file I/O, a CPU-heavy loop -- so the one thread running the event loop stops and every other task, heartbeat and timeout stalls with it; or calling a coroutine function without `await`, which creates a coroutine object and runs none of its body, so the work silently never happens"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:typed:blocks-the-loop + compiler:mypy:unused-coroutine + pack-test:lib.runtime_guards", uncovered = "a long computation in a coroutine that no test runs", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. Both halves are invisible to a test that runs one task: a blocking call is slow but correct when nothing else is waiting on the loop, and an un-awaited call raises nothing, leaving only a warning printed whenever the abandoned object happens to be collected."
+++

An event loop is one thread taking turns. A coroutine gives up its turn only at an `await` on
something that actually suspends. Anything else it does — a `time.sleep(1)`, a synchronous
HTTP request, a synchronous driver's query, a parse of a large document — holds the loop for
its whole duration, and every other task waits: health checks miss, timeouts fire late, a
websocket stops answering pings.

```python
async def poll() -> None:
    time.sleep(5)              # every task on the loop stalls for 5 s
    await asyncio.sleep(5)     # suspends; the others run
```

* **Use the async form of every I/O library** — `asyncio.sleep`, an async HTTP client, an
  async database driver. A synchronous client inside `async def` is a blocking call however
  briefly it usually returns.
* **Push unavoidable blocking work off the loop**: `await asyncio.to_thread(fn, *args)`
  (3.9+) for blocking I/O; a process pool through `loop.run_in_executor` for CPU-bound work,
  because a thread does not escape the GIL (`[R:the-gil-is-not-a-lock]`).
* **Never start a loop from inside a coroutine.** `asyncio.run()` or
  `run_until_complete()` called from code already on a running loop raises; async is async
  all the way up (`[R:async-all-the-way]`).

Measure rather than infer: asyncio's debug mode (`PYTHONASYNCIODEBUG=1`) logs every callback
that holds the loop for longer than 100 ms, and ruff's `ASYNC` family flags the known blocking
calls inside `async def`. It does not see a blocking call one function further down, a synchronous
database or Redis client, or a long computation.

The second half is quieter still. `fetch(url)` without `await`, where `fetch` is
`async def`, returns a coroutine object and executes no line of its body. The only signal is
`RuntimeWarning: coroutine 'fetch' was never awaited`, printed when the object is collected —
after the fact and easy to lose in a log. Let the type checker catch it: mypy (`unused-coroutine`) and
pyright (`reportUnusedCoroutine`) both report it by default. mypy's `unused-awaitable`, which you
must enable, adds a dropped task or future.

**In tests, `-W error::RuntimeWarning` alone does not fail anything.** The warning comes while the object
is being destroyed, where an exception cannot be raised: Python prints it and exits 0, and pytest
passes. Set pytest's `filterwarnings = ["error"]`, which also turns its
`PytestUnraisableExceptionWarning` into a failure.

Failure-mode check, for every call inside a coroutine: **does this suspend, or does it hold
the loop until it returns — and is its result awaited?**
