+++
tag = "R:a-copy-is-one-level-deep"
title = "Assignment shares and a copy is shallow: decide which one you mean"
error_class = "Treating assignment, slicing, `list()`, `dict.copy()` or `copy.copy()` as producing an independent value, or mutating an argument the caller still holds -- so a change through one name appears through another: a grid built with `[[0] * n] * m` holds one row m times, a configuration copied for a test leaks its nested edits into the next test, and a function that sorts or appends to its parameter rewrites the caller's data"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits tornado 1c0b97a4; aiohttp 35c979be; redis-py 6edf0f8, 273f032 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:typed:mutates-argument + lint:typed:shallow-copy-of-nested + lint:typed:repeated-mutable", uncovered = "a plain assignment that was taken for a copy, and a change made one function further down", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. Python is the language in this corpus where every name is a reference and no copy is deep by default, so the aliasing that Rust's borrow checker refuses at compile time arrives here as a value changing under a name nobody wrote to."
+++

Assignment never copies in Python; it binds another name to the same object. Every copy the
standard library offers by default — slicing, `list(x)`, `x.copy()`, `dict(x)`,
`copy.copy` — is **shallow**: a new outer container holding the same inner objects.

```python
grid = [[0] * 3] * 3       # one row, referenced three times
grid[0][0] = 1             # [[1, 0, 0], [1, 0, 0], [1, 0, 0]]

base = {"limits": {"max": 10}}
cfg = base.copy()
cfg["limits"]["max"] = 99  # base["limits"]["max"] is now 99 too
```

The type checker holds the first of these: annotate a parameter as `Sequence` or `Mapping`, and
`xs.sort()` or `cfg["a"] = 1` in the body is an error. No public linter
finds `[[0] * n] * m`.

Three disciplines, in order of preference:

* **Do not mutate what you were given.** A function that receives a list returns a new one —
  `sorted(xs)`, not `xs.sort()`; `[*xs, x]`, not `xs.append(x)`. The caller's data is the
  caller's. Where in-place mutation is the point, the name says so and the return is `None`,
  as the standard library's own in-place methods do, so nobody mistakes it for a function.
* **Make shared data immutable**, so the question has no wrong answer: `tuple` over `list`,
  `frozenset` over `set`, `types.MappingProxyType` for a read-only view of a dict, and frozen
  dataclasses for records (`[R:a-value-type-is-frozen-and-validated]`). An object nobody can
  change can be shared freely.
* **When an independent copy is genuinely needed, say how deep.** `copy.deepcopy` for nested
  data; a comprehension, `[[0] * n for _ in range(m)]`, for a grid. A deep copy is not free
  and not always right — it follows every reference, including ones to objects that must
  stay shared, such as a lock, a logger or a connection — so it is a decision, not a reflex.

Failure-mode check, for every value that crosses a function boundary or is "copied": **if
someone mutates an inner object through either name, who else sees the change?**
