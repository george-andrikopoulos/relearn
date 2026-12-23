+++
tag = "R:a-default-argument-is-evaluated-once"
title = "A default argument is evaluated once, so it is never a mutable object or a call"
error_class = "Giving a parameter a mutable default, or one computed by a call, as if evaluated per call, so every call that omits the argument shares one object"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits cpython 5a15e73789; starlette f934a65 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:ruff:B006 + lint:ruff:B008 + lint:typed:shared-default", uncovered = "a default that is a named instance of a mutable class of your own", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 when `domain-python` was created. The corpus carried a Rust and a Java discipline and nothing for Python, although `python` had been in `emit::domain_globs` from the start -- a Python home would have attached on reading any `.py` file, and there was nothing to attach. This rule leads the set because its failure passes every test that calls the function once: the second call is the one that is wrong."
+++

A default value is evaluated **once, when the `def` statement executes**, and stored on the
function. Every call that omits the argument receives that same object, so state leaks between
calls, between requests and between tests.

```python
def add_tag(tag, tags=[]):        # one list, created at import
    tags.append(tag)
    return tags

add_tag("a")   # ['a']
add_tag("b")   # ['a', 'b']  -- the first caller's state
```

* **Default to `None` and build the object in the body.** This covers a list, a dict, a set and any
  instance:

```python
def add_tag(tag: str, tags: list[str] | None = None) -> list[str]:
    tags = [] if tags is None else tags
    ...
```

* **Test it with `is None`, not truthiness.** `tags or []` replaces a caller's deliberately empty
  list with a fresh one, so a caller who passed a list to be filled gets back a different object.
* **Never call a function in a default.** `def log(msg, at=datetime.now())` stamps every record with
  the import time. `def f(cfg=load_config())` reads the configuration once, at import, before
  anything could have set it up. A default is a constant; if it is not a constant, it is not a
  default.
* **In a dataclass, write `field(default_factory=list)`.** Dataclasses refuse a default that cannot be
  hashed, such as a list, for exactly this reason. They accept an instance of an ordinary class,
  `cfg: Config = Config()`, and every object then shares it. ruff's `RUF009` finds that one.
* **Turn on ruff's `B006` and `B008`.** They catch a mutable default and a call in a default, at the
  definition. A linter holds this; attention does not.

Failure-mode check, for every default: **is this expression's value the same object on every call,
and is that what I meant?**

`None` here is not a sentinel in the `[R:no-sentinel-values]` sense: `| None` puts the absent case in
the type, and the type checker makes the body handle it. The truthiness half is
`[R:truthiness-is-not-presence]`.
