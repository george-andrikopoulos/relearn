+++
tag = "R:a-default-argument-is-evaluated-once"
title = "A default argument is evaluated once, so it is never a mutable object or a call"
error_class = "Giving a parameter a mutable default -- a list, dict, set or instance -- or a default computed by a call such as `datetime.now()`, on the belief that it is evaluated per call, so every call that omits the argument shares one object created when `def` ran: state leaks between calls, between requests and between tests, and the default timestamp is the import time"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-12 when `domain-python` was created. The corpus carried a Rust and a Java discipline and nothing for Python, although `python` had been in `emit::domain_globs` from the start -- a Python home would have attached on reading any `.py` file, and there was nothing to attach. This rule leads the set because its failure passes every test that calls the function once: the second call is the one that is wrong."
+++

A default value is an expression evaluated **once, when the `def` statement executes**, and
the resulting object is stored on the function. Every call that omits the argument receives
that same object.

```python
def add_tag(tag, tags=[]):        # one list, created at import
    tags.append(tag)
    return tags

add_tag("a")   # ['a']
add_tag("b")   # ['a', 'b']  -- the first caller's state
```

The remedy is `None` as the default and construction in the body:

```python
def add_tag(tag: str, tags: list[str] | None = None) -> list[str]:
    tags = [] if tags is None else tags
    ...
```

`None` here is not a sentinel in the `[R:no-sentinel-values]` sense: the annotation
`| None` puts the absent case in the type, and the type checker makes the body handle it.
Test it with `is None`, not truthiness — `tags or []` replaces a caller's deliberately
empty list with a fresh one, so a caller who passed a list to be filled gets back a
different object (`[R:truthiness-is-not-presence]`).

The same evaluation rule produces the less obvious half. `def log(msg, at=datetime.now())`
stamps every record with the time the module was imported, and `def f(cfg=load_config())`
reads the configuration once, at import, before anything could have set it up. **A default
is a constant; if it is not a constant, it is not a default.** Dataclasses refuse a bare
mutable default for exactly this reason, and `field(default_factory=list)` is the construct.

The control that holds this is a linter, not attention: ruff's `B006` (mutable argument
default) and `B008` (function call in a default) catch both halves at the definition.

Failure-mode check, for every default: **is this expression's value the same object on
every call, and is that what I meant?**
