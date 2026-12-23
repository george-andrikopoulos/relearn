+++
tag = "R:an-iterator-is-consumed-once"
title = "An iterator yields its items once, and a second pass silently sees nothing"
error_class = "Iterating a generator, `map`, `filter`, `zip`, file object or other iterator a second time -- a validation pass then a processing pass, a `len(list(it))` to count it first, a helper that checks `any(...)` before the caller loops -- so the second consumer receives an empty sequence and computes a total of zero, writes no rows, or reports that every check passed, with no error at any point"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits sqlalchemy a1a59d3a0 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:typed:iterator-read-twice + lint:ruff:B031", uncovered = "an iterator kept in an attribute and read by two methods", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. It earns a rule because the second pass returns a plausible answer rather than a wrong-looking one -- zero, an empty file, no violations -- which is the silent-failure shape this corpus keeps naming."
+++

An *iterable* can be iterated many times; an *iterator* once. A `list` is an iterable. A
generator, `map`, `filter`, `zip`, `enumerate`, `reversed`, a `csv.reader` and an open file
are iterators: each item is produced once and gone, and a second loop over an exhausted
iterator is **an empty loop, not an error**.

```python
rows = (parse(line) for line in f)
if not all(r.valid for r in rows):     # consumes rows, all of them if all are valid
    raise BadInput
total = sum(r.amount for r in rows)    # sums what is left: 0
```

`all()` over an empty iterator is `True`, `sum()` is `0`, and a `for` loop runs zero times.
Every one of those is a confident answer.

* **The signature states the number of passes.** `Iterable[T]` is a promise to iterate
  once. A body that iterates twice asks for `Sequence[T]` (or `Collection[T]`), and then a
  caller passing a generator is a type error at the gate instead of a silent empty pass
  (`[R:a-type-hint-is-checked-or-it-is-a-comment]`). Inside, `items = list(items)` is the
  honest conversion when the function must accept any iterable.
* **Never peek by consuming.** `next(it)` to test for emptiness removes the first item.
  Materialise, or use `itertools.tee` — which buffers everything one branch is ahead of the
  other, so it is no cheaper than a list when one branch runs to the end first.
* **A generator is the right shape for one streaming pass** over data too large to hold.
  That is the reason to keep it, and the reason to keep its consumer to one loop.

Failure-mode check, for every iterable a function receives or builds: **how many times is
this iterated, and what does the second pass see?**
