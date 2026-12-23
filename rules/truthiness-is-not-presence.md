+++
tag = "R:truthiness-is-not-presence"
title = "Test for None with `is None`, never by truthiness, and use `is` for nothing but singletons"
error_class = "Writing `if x:`, `if not x:` or `x or default` to mean 'was a value supplied' when 0, 0.0, an empty string, an empty list and False are valid values -- so a zero quantity is treated as missing, an explicitly empty list is replaced by a default, a price of 0.0 takes the fallback -- and comparing values with `is`, which agrees with `==` for small integers and interned strings and then stops agreeing"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits celery 1ea3d4f6; poetry 1c61afe3, e6f1ded9; redis-py 5294559; airflow 37ab48778c; pandas 52f50f0578 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:typed:truth-of-optional + lint:typed:truth-of-unknown + lint:typed:is-on-value", uncovered = "a type without None, where zero or the empty value was made to mean absent", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. It is the Python form of the sentinel problem the global layer already names: the language gives every value a truth value, so every falsy value is available as an accidental sentinel for absent, and the code that relies on it rarely checks whether zero was legitimate."
+++

Truthiness answers **is this empty or zero?**, and Python lets it stand in for **is this
present?** Those are the same question only when no empty or zero value is legitimate —
and the code that relies on it rarely checks.

```python
def ship(qty: int | None = None) -> None:
    qty = qty or DEFAULT_QTY      # ship(qty=0) ships the default quantity
```

* **Presence is tested with `is None` / `is not None`**, always, where the type is
  `T | None`. The type checker narrows on it and no reader can misread it.
* **Emptiness is tested by truthiness only where the type cannot be `None`** and emptiness
  is genuinely the question — `if not items:` on a `list[Item]`. There it is the idiom, and
  correct.
* **`x or default` is a falsiness fallback, not a `None` fallback.** Write
  `default if x is None else x`.

Settings suffer most, because zero and `False` are what a careful user writes. Celery polled for ever on
`timeout=0`, Poetry ignored `verify=False`, Airflow ignored `retries=0`, and redis-py dropped a search
radius of zero. No linter finds this. A property test does: for every value of the type, what the caller gave
is what is used.

`is` compares identity. Use it for singletons — `None`, `Ellipsis`, `NotImplemented` — and
for enum members, and for nothing else. `x is 256` is true on CPython and `x is 257` was
false up to 3.14 and true on 3.15, because small integers are cached and the
cache grew; string identity depends on interning. The answer
changes with the value and the implementation, which is the worst kind of correct in
testing — `[R:identity-is-not-equality-for-boxes]` is the same hazard in Java. ruff's
`F632` flags `is` against a literal, and the interpreter itself warns since 3.8.

This is `[R:no-sentinel-values]` at the level of the language: `None` is the one value whose
meaning is *absent*, and `is None` is the one test that means only that.

Failure-mode check, for every condition on a value that may be absent: **can this value be
0, empty or False legitimately — and if it is, which branch runs?**
