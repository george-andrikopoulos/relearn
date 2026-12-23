+++
tag = "R:every-task-has-an-owner"
title = "Every task and thread has an owner that holds a reference and awaits its outcome"
error_class = "Starting background work with `asyncio.create_task` or `ensure_future` and discarding the returned task -- so the event loop, which keeps only a weak reference, may let it be garbage-collected mid-execution, and an exception it raises is never retrieved and surfaces, if at all, as a log line when the task object dies -- or starting threads and executor futures whose results nothing reads, so their failures are silent"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits tornado bffed1aa; redis-py 56b254e; uvicorn 83303ff -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:typed:task-without-owner + lint:typed:result-may-be-unread + lint:ruff:TID251[asyncio.create_task]", uncovered = "a task or a future that a library starts", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. The asyncio documentation states the weak-reference hazard in a warning box on `create_task` itself, which is the clearest sign it is an error class rather than an edge case: the shortest way to start background work is the one that can lose it."
+++

A task nobody holds is a task nobody can cancel, wait for, or hear fail. The event loop keeps
only weak references to tasks, so a task whose result is not saved can disappear
mid-execution; and an exception in a task is delivered only to whoever awaits it.

```python
asyncio.create_task(send_metrics())       # may be collected; its error is lost

async with asyncio.TaskGroup() as tg:     # 3.11+
    tg.create_task(send_metrics())
    tg.create_task(refresh_cache())
# both have finished here; if one failed, the other was cancelled and the error raised
```

* **Structured concurrency is the default**: `asyncio.TaskGroup`, or a nursery in `anyio` or
  `trio`. Child tasks cannot outlive the block, a failure in one cancels its siblings, and the
  errors arrive as an `ExceptionGroup` the caller handles with `except*`. The owner of every
  task is the block, visibly.
* **A genuinely long-lived background task belongs to an object with a lifecycle** — a
  service with `start()` and `stop()` — that keeps its tasks in a set, discards each on
  completion with `add_done_callback`, reads each one's exception there, and cancels and
  awaits the rest on shutdown.
* **`asyncio.gather` is not an owner.** Without `return_exceptions=True` it propagates the
  first failure and leaves the other awaitables running with nobody waiting for them; with
  it, failures arrive as values that must be checked as values. `TaskGroup` has neither
  problem.
* **Threads get the same owner**: a `ThreadPoolExecutor` in a `with` block whose futures are
  collected, rather than `Thread(...).start()` and a hope. A future's exception is raised only
  by `result()`; a future nobody collects fails silently.

ruff's `RUF006` flags a `create_task` whose result is discarded, and one bound to a name that is never
used. It does not see `loop.create_task`, a thread or an executor future. mypy's
`unused-awaitable` finds the dropped task by its type, so also through a helper that returns one.

Failure-mode check, for every task or thread started: **who awaits this, who cancels it on
shutdown, and where does its exception go?**
