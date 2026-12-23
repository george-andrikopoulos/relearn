+++
tag = "R:a-cancelled-await-leaves-shared-state-whole"
title = "Cancellation can arrive at any await: leave shared state whole at each one"
error_class = "Changing shared state in steps with an await between them, or cancelling a future that others also wait for, so that one cancelled caller corrupts a stream or fails for everyone else"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits aiohttp 5c75e63b, 9df7b2bc, 2f710a99, dea24897; cpython a3ea5d29f5, 49c43f7de0; celery 93b5ba0f; redis-py 30bd3cf, be1af1d -- read 2026-12-23"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. In aiohttp a cancelled write left a compressor with half a message in it, and the next message on that connection was corrupt. No Python was installed on the machine where this was written, so the example has not been run."
+++

`task.cancel()`, a timeout and a failed sibling in a `TaskGroup` all raise `CancelledError` at the `await`
where the task is waiting. The code after it does not run.

```python
async def send(self, data):
    async with self._lock:
        chunk = await run(self._zip.compress, data)   # cancelled here: the compressor
        self._transport.write(chunk)                  # holds data that was never sent
```

* **Between two changes that belong together, do not `await`.** Compute first, then change everything
  at once.
* **If the steps cannot be split, run them in a task of their own** and wait with `asyncio.shield`.
  Keep a reference to that task (`[R:every-task-has-an-owner]`), and wait for it again after a
  cancel before the next caller starts.
* **If you cannot finish, mark the object as broken** and close it. A connection whose state is unknown
  must not go back to the pool.
* **Cleanup awaits too, so it can be cancelled as well.** Take the reference off the object first, then
  release under `asyncio.shield`. In redis-py a cancelled `aclose()` left the connection counted as in use
  for ever.
* **Give each waiter its own future.** When several tasks await one bare future, cancelling one task
  cancels it for all.
* **Undo in `finally` or `except BaseException`, then `raise`.** `except Exception` does not see
  `CancelledError`. Swallowing it breaks `timeout` and `TaskGroup`.
* **Report a cancelled job as cancelled.** Celery returned the success shape for a killed task, and the
  message was lost.
* **Test it**: cancel at each `await` in turn, then use the object again.

Failure-mode check, for each `await` in a method that changes `self`: **if it raised here, could the next
caller still use this object?**

The Rust form is `[R:a-dropped-future-stops-at-its-await]`.
