+++
tag = "R:a-closure-binds-the-name-not-the-value"
title = "A closure captures a variable, not its value at the time it was made"
error_class = "Creating functions inside a loop -- lambdas for callbacks, handlers registered per item, test cases built per element -- that refer to the loop variable, expecting each to see the value of its own iteration, so every one of them sees the value the variable held when the loop ended and all of them act on the last item"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits airflow af0a3770a6; poetry 113f9fa9 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:ruff:B023 + lint:typed:late-binding", uncovered = "a lambda that a function called from the loop makes from a shared, changing object", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. It is a rule rather than a style note because nothing fails: every callback runs, every one produces a plausible result, and all of the results are about the same item."
+++

Python closures are late-binding: a nested function looks its free variables up **when it
is called**, in the enclosing scope — and after the loop, the loop variable in that scope
holds only its final value.

```python
handlers = [lambda: print(i) for i in range(3)]
for h in handlers:
    h()                     # 2, 2, 2
```

Nothing raises. Registered button handlers all act on the last button; per-item retries all
retry the last item; tests that build cases in a loop all test one case and all pass.

Bind the value at creation time, explicitly:

* **`functools.partial(handle, item)`** — the clearest, and it carries the argument in its
  repr, so a debugger shows which item each callable holds.
* **A factory function**, `def make(item): return lambda: handle(item)` — a new scope per
  call, so each closure has its own variable.
* **A default argument**, `lambda item=item: handle(item)` — it works, but it adds a
  parameter a caller can override, and it reads as the mistake in
  `[R:a-default-argument-is-evaluated-once]`. Prefer the first two.

The capture is mechanical to find: ruff's `B023` (function uses loop variable) flags it at
the definition.

Failure-mode check, for every function defined inside a loop or comprehension: **when this
runs, which iteration's value will the name hold?** If the answer is "whichever ran last",
bind it now.
