+++
tag = "R:a-cached-method-keeps-its-instance"
title = "Do not put lru_cache on a method: the cache holds every instance"
error_class = "Decorating a method with functools.lru_cache or cache, or caching on a key that callers choose freely, so that a cache owned by the class keeps instances and long keys alive for the life of the process"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits pytest 614f5394b; poetry dba8df11; pip 24f460085; django c88b304cc2 -- read 2026-12-23"
status = { kind = "partial", by = "lint:typed:cached-method + lint:typed:cache-holds-argument + lint:typed:endless-cache", uncovered = "whether a key that comes from outside is short enough to keep", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three projects had removed it from their methods. Django had a security fix for the other half: a language code of any length, sent by a client, was kept as a cache key. The example ran on Python 3.12 and 3.14."
+++

There is one cache, on the function, and `self` is part of each key. So the cache owns the instance.

```python
class Report:
    @lru_cache(maxsize=128)
    def total(self, column):       # after `del report` and a collection, the report is still alive
        return sum(row[column] for row in self.rows)

    @cached_property
    def total_of_first(self):      # stored on the instance, and freed with it
        return sum(row[0] for row in self.rows)
```

* **For a value without arguments, use `functools.cached_property`.** It is not computed again when the
  fields change, and a class with `__slots__` raises `TypeError` unless `__dict__` is one of them.
* **For a method with arguments, make the cache in `__init__`**: `self.total = lru_cache(128)(self._total)`.
  It dies with the instance, though only the cyclic collector frees that pair.
* **Or cache a module-level function** that takes the values it needs, not `self`.
* **`maxsize` is shared by all instances.** With `maxsize=2` and three objects in turn, each call missed.
* **`self` is compared with `==`.** Two equal instances share one answer, even if other fields differ.
* **Return something nobody can change.** Every caller gets the same object (`[R:a-copy-is-one-level-deep]`).
* **Check the length of a key from outside before the cached call**, not in it. `maxsize` counts entries,
  not bytes.
* **Turn on ruff's `B019`.** It finds `lru_cache` and `cache` on a method.

Failure-mode check: **when the last user of this object lets it go, what still holds it?**
