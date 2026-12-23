+++
tag = "R:catch-only-what-you-can-handle"
title = "Catch the exception you can handle, keep its cause, and never swallow the rest"
error_class = "Catching more than the handler can deal with, or losing the cause, so a bug, a cancellation or Ctrl-C is swallowed and becomes a silently wrong result"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits anyio 003e5d6; celery 9258b0bb; psycopg bf06859d, 534e0cba; cpython 59cba59b15 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:ruff:BLE001 + lint:ruff:S110 + lint:typed:own-bug-caught", uncovered = "a named exception that the handler turns into a wrong answer", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. Python's exceptions are unchecked and its broadest handler is one keyword, so the handler that hides a typo as an outage is the shortest one to write; the rule exists because the shortest handler is also the one that catches cancellation."
+++

A handler is a claim: **I know what this failure means and what to do instead.**

* **Catch exactly the exceptions for which that claim is true**, around the smallest block that can
  raise them.
* **Never write a bare `except:` or `except BaseException:`** outside the outermost frame of a
  program. They catch `KeyboardInterrupt`, `SystemExit` and, since 3.8, `asyncio.CancelledError`. A
  handler meant for a network error then makes the process ignore Ctrl-C and turns a cancelled task into
  one that keeps running. If cleanup is the point, `finally` or a `with` block does it without catching
  anything.
* **Keep `except Exception` for a boundary**: a request handler, a worker loop, a plugin call. The
  policy there is "record it and keep serving", and it records the traceback (`logger.exception`), not
  only a message. Inside library code it reports every bug in the `try` block as the failure it was
  meant for: an `AttributeError` from a typo becomes "service unavailable".
* **Give a reason beside `except ...: pass`.** It is a decision to lose information. Usually the
  honest form is `contextlib.suppress(FileNotFoundError)`: narrow, and named.
* **Translate with `raise New(...) from err`.** The traceback then reads "The above exception was the
  direct cause". Without `from`, Python still chains, but labels it "During handling of the above
  exception, another exception occurred", which reads as a second bug. Use `from None` only to hide the
  cause on purpose, at a public boundary.
* **Raise a type that names the failure**, not a bare `Exception` or `ValueError` whose message is the
  only description. A package defines one base exception and a subclass per condition a caller can act
  on, with the values as attributes, so a handler matches on type and reads fields instead of parsing a
  message. Pass the values to `super().__init__` by position, `PortOutOfRange(70000)`: a keyword-only
  parameter breaks a process pool (`[R:an-exception-survives-pickling]`).
* **Look up first, call afterwards.** `try: obj.send(x)` with `except AttributeError` also catches an
  `AttributeError` from inside `send`. Get the method inside the `try` and call it after. anyio and Celery
  each hid a real bug this way.
* **Turn on ruff's `E722`, `BLE001`, `S110` and `B904`.** They catch a bare `except`, a blind `except
  Exception`, `try`-`except`-`pass`, and a raise without `from` inside `except`.

Failure-mode check, for every handler: **what does this `except` actually catch, bugs inside its `try`
block included, and what does the program do instead for each?**

Naming the failure is `[R:exceptions-name-what-failed]` in Java and `[R:errors-name-what-failed]` in Rust.
