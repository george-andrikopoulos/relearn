+++
tag = "R:a-value-type-is-frozen-and-validated"
title = "A value type is a frozen dataclass that validates in its constructor, with raise, never assert"
error_class = "Modelling domain values as bare dicts, tuples or mutable classes, validating them at call sites instead of once at construction, validating with `assert` -- which `python -O` removes -- or defining `__eq__` without settling `__hash__`, so invalid instances exist and travel, the checks vanish in an optimised deployment, and an object used as a dict key or set member is either unhashable or silently lost when a field it hashes on changes"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:typed:dataclass-not-frozen + lint:typed:mutable-field-in-frozen + lint:ruff:S101", uncovered = "a dict or tuple used as a record, and a constructor that checks nothing", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. Python can make no field private and no constructor exclusive, so the global rule about unrepresentable illegal states can only be approximated here; this rule fixes the approximation as the default shape rather than leaving it to care."
+++

Python cannot make fields private or construction exclusive, so
`[R:make-illegal-states-unrepresentable]` and `[R:parse-dont-validate]` are approximated with
the constructs that come closest — and the approximation is the default shape of a value,
not a careful exception.

```python
@dataclass(frozen=True, slots=True)
class Port:
    value: int

    def __post_init__(self) -> None:
        if not 1 <= self.value <= 65535:
            raise ValueError(f"port out of range: {self.value}")
```

* **Frozen.** `frozen=True` makes assignment after construction raise, so the check in
  `__post_init__` stays true for the object's life; a mutable dataclass validated at
  construction is valid until the first assignment. `slots=True` (3.10+) refuses attributes
  the class does not declare, so a misspelt field is an error rather than a new attribute.
* **Validate in the constructor, and raise.** `__post_init__`, or a classmethod named for the
  source (`Port.parse(s: str)`) when parsing is involved. **Never `assert`**: assertions are
  compiled out under `-O` and `PYTHONOPTIMIZE`, so validation written as `assert` holds in
  development and disappears in the deployment that matters. An `assert` states what the
  code believes is already true; it is not a check on input. ruff's `S101` finds them.
* **Frozen is one level deep.** A `list` field in a frozen class can still be changed, and it makes the
  instance unhashable. Use `tuple` and `frozenset` for the fields.
* **Equality and hashing are one decision.** Defining `__eq__` in a class silently sets
  `__hash__` to `None`, and a non-frozen `@dataclass` does the same, so instances become
  unhashable. Frozen with `eq=True` generates a consistent `__hash__`. Do not reach for
  `unsafe_hash=True` on a mutable class: an object whose hash changes while it sits in a set
  is lost inside it, the failure `[R:equality-is-one-contract]` describes for Java. A type
  used as a key is frozen, or it is not used as a key.
* **A dict is not a record.** `{"host": ..., "port": ...}` has no type, accepts any key,
  misspells silently and validates nothing. Internally, a dataclass; at an external JSON
  boundary, a parse into one, or a pydantic model, which is the same discipline with a
  library carrying it. `TypedDict` types dicts you do not control; it does not model values
  you do.

`frozen` is enforced by `__setattr__`, and `object.__setattr__` defeats it. That is the
escape hatch for normalising a field inside `__post_init__`, and nowhere else.

Failure-mode check, for every domain value: **where is the one place an invalid instance is
refused, and does that place survive `python -O`?**
