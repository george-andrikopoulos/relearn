+++
tag = "R:a-string-is-a-list-of-letters"
title = "A function that wants several strings refuses a single string"
error_class = "Taking an Iterable or Sequence of strings and accepting one bare string, so that the program works on its letters, and a setting meant to protect or select something silently matches the wrong things"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits airflow b528a94154, 154e3c8cdf, 906ce986e9, 24d41b8909; django 84d7c93feb, f19284b85a; redis-py 0f3a2eb -- read 2026-12-23"
status = { kind = "partial", by = "type:lib.shapes.SequenceNotStr + lint:typed:bare-string-fits + lint:typed:string-passed-as-list", uncovered = "a string given to a parameter with no annotation, or of a wider type, such as Iterable[object]", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three projects had fixed it, two of them several times. In Airflow an extension list written as \".bat\" meant any value that ended in b, a, t or a dot, and the file of that name was loaded in its place. Checked with mypy 2.5 and pyright 1.1.414."
+++

A `str` is a `Sequence[str]`. Its items are its letters. The type checker agrees, so nobody complains.

```python
def load(fields: Sequence[str]) -> set[str]:
    return set(fields)

load("chat_id")       # {'c', 'h', 'a', 't', '_', 'i', 'd'}, and mypy --strict is satisfied
load(("chat_id"))     # the same: without the comma it is not a tuple

def load(fields: list[str] | tuple[str, ...]) -> set[str]: ...    # now both calls are type errors
```

* **Write the parameter as `list[str] | tuple[str, ...]`**, or `Collection[Field]` with a type of your own
  for the item. `Sequence[str]` and `Iterable[str]` both accept a bare string.
  This also refuses a set, dictionary keys and a generator, so add what your callers really pass.
* **At a boundary, refuse it by name**: `if isinstance(fields, str): raise TypeError(...)`. Settings, URL
  parameters and class attributes are not type-checked.
* **Refuse, or wrap it as `[fields]`, but do it once, where the value comes in.** Airflow wrapped one of two
  such settings, and the other one was read letter by letter.
* **Never write `list(value)` on something that may be one string.** `list("ConnectionError")` is fifteen
  letters. redis-py put them in an `except`.
* **Most dangerous in an allow-list**, a list of extensions or a list of recipients.

Failure-mode check: **what does this function do if somebody forgets the brackets?**

The checker that holds the first point is `[R:a-type-hint-is-checked-or-it-is-a-comment]`.
