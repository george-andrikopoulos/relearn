+++
tag = "R:a-kept-exception-keeps-its-frames"
title = "Do not keep an exception after you have handled it: it holds every local on its traceback"
error_class = "Storing a caught exception in a local, an attribute or a module-level instance, so that its traceback keeps each frame and all its variables alive, and memory grows with every error"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits redis-py 547efc3, 0fb05c7; aiohttp dfbf782b, 9d4e1161, af56a675; celery 4c7443d1; starlette 1a01a02 -- read 2026-12-23; extended from commits anyio f94ec6b, 163f10c, 7e13c49; pytest 4637f7cc2; cpython 13bea17666; trio 257e5ba7; psycopg b5361932, read 2026-12-23"
status = { kind = "partial", by = "lint:typed:exception-kept + lint:typed:shared-exception-raised + pack-test:frames_left_in_cycles", uncovered = "an exception passed to a function that keeps it", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had fixed it. Celery reports about 70 MB kept by 500 failing tasks, and 0.6 MB after the fix. The example ran the same day on Python 3.12, 3.14 and 3.15, with and without the GIL: without the first `error = None` or the `del`, a local of the frame stayed alive."
+++

An exception holds its traceback, the traceback holds the frames, and a frame holds its local variables. If
one of those variables is the exception, that is a cycle, and only the cyclic collector can free it.

```python
error = None
for node in nodes:
    try:
        reply = node.ask()
        error = None           # answered: let the earlier error go
        break
    except ConnectionError as e:
        error = e              # `as e` is deleted at the end of the block; this name is not
if error is not None:
    try:
        raise error
    finally:
        del error              # the frame no longer refers to its own exception
```

* **Keep text, not the exception**, if you only want to report it: `traceback.format_exception(e)`,
  or `traceback.TracebackException.from_exception(e)`, which keeps no frame.
* **Clear the name on every way out**, also on the path where a later attempt succeeded.
* **Never raise one shared instance**, such as a constant `NOT_FOUND = HTTPException(404)`. Its traceback
  gets longer with each request: after 100 raises it had 200 entries and kept all 100 frames. Raise a new
  one each time.
* **A queue, a future or a connection that stores an error clears it on close.**
* **Drop it with `e.__traceback__ = None`** when the object must live on. Do the same for `e.__cause__` and
  `e.__context__`: each has a traceback of its own, and it still holds its frames.
* **Do not answer with `gc.collect()`.** The frames also hold sockets and request bodies until then.
* **Test it**: `gc.disable()`, cause the error, and check with a `weakref` that a local of that frame is
  gone.

Failure-mode check: **after this error is handled, which name still points at it?**

Which exceptions to catch is `[R:catch-only-what-you-can-handle]`.
