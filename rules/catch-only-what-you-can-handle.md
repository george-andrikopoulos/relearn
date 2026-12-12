+++
tag = "R:catch-only-what-you-can-handle"
title = "Catch the exception you can handle, keep its cause, and never swallow the rest"
error_class = "A bare `except:`, an `except Exception: pass`, or a broad handler that logs a message and continues -- so KeyboardInterrupt, SystemExit and task cancellation are caught along with the bug, a programming error becomes a silently wrong result, and a translated exception raised without `from` buries the cause a reader needed; or raising a bare `Exception` or `ValueError` whose message string is the only description of what failed"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. Python's exceptions are unchecked and its broadest handler is one keyword, so the handler that hides a typo as an outage is the shortest one to write; the rule exists because the shortest handler is also the one that catches cancellation."
+++

A handler is a claim: **I know what this failure means and what to do instead.** Catch
exactly the exceptions for which that claim is true, around the smallest block that can
raise them.

* **Never a bare `except:` or `except BaseException:`** outside the outermost frame of a
  program. They catch `KeyboardInterrupt`, `SystemExit` and — since 3.8 —
  `asyncio.CancelledError`, so a handler meant for a network error makes the process ignore
  Ctrl-C and turns a cancelled task into one that keeps running. If cleanup is the point,
  `finally` or a `with` block does it without catching anything.
* **`except Exception` belongs at a boundary** — a request handler, a worker loop, a plugin
  call — where the policy is "record it and keep serving", and it records the traceback
  (`logger.exception`), not just a message. Inside library code it hides every bug in the
  `try` block as the failure it was meant for: an `AttributeError` from a typo is reported as
  "service unavailable".
* **`except ...: pass` is a decision to lose information** and needs a reason beside it.
  Usually the honest form is `contextlib.suppress(FileNotFoundError)` — narrow, and named.
* **Translate with `raise New(...) from err`.** The traceback then reads "The above exception
  was the direct cause". Without `from`, Python still chains, but labels it "During handling
  of the above exception, another exception occurred", which reads as a second bug.
  `from None` hides the cause on purpose, at a public boundary, and only on purpose.
* **Raise a type that names the failure.** A package defines one base exception and a
  subclass per condition a caller can act on, with the values as attributes
  (`PortOutOfRange(port=70000)`), so a handler matches on type and reads fields instead of
  parsing a message (`[R:exceptions-name-what-failed]` is the same discipline in Java,
  `[R:errors-name-what-failed]` in Rust).

ruff holds most of this mechanically: `E722` (bare `except`), `BLE001` (blind
`except Exception`), `S110` (`try`-`except`-`pass`) and `B904` (raise without `from` inside
`except`).

Failure-mode check, for every handler: **list what this `except` actually catches —
including the bugs inside its `try` block — and say what the program does instead for each.**
