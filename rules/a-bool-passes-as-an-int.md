+++
tag = "R:a-bool-passes-as-an-int"
title = "Refuse True where a number is meant"
error_class = "Checking a number from outside with `isinstance(x, int)`, so that `true` in a JSON document or a configuration passes and is used as 1"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits redis-py a1788da; synapse a134e626e; pytest 8a9713a81; lancedb 413cdfc8 -- read 2026-12-23"
status = { kind = "partial", by = "lint:typed:true-passes-as-int + pack-test:true_taken_as_number", uncovered = "a conversion such as int(True), and a parameter annotated as int that is handed True", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. In synapse a room accepted `true` as a power level, which the specification for that room version does not permit."
+++

`bool` is a subclass of `int`, and `True` is 1 in every calculation.

```python
port = json.loads('{"port": true}')["port"]
isinstance(port, int) and 0 < port < 65536      # True
f"{port:d}"                                     # '1'

type(port) is int                               # False
```

* **Test `type(x) is int`** for a value from JSON, YAML or a caller. Or refuse `bool` first, if subclasses of
  `int` are welcome.
* **Ask before you convert.** `int(True)` and `operator.index(True)` both give 1.
* **Order a chain of checks with `bool` before `int`.** `match True: case int():` takes it too.
* **Remember numpy.** `np.bool_` is not a `bool`, so lancedb tests for it by name.
* **Do not mix them as keys.** `{1: "a", True: "b"}` is `{1: "b"}`.
* **In a parser library, look for the strict mode** and send it `true` once to see.
* **Put `True` into the test for every numeric field**, beside the text and the negative number.

Failure-mode check: **what does this field do with `true`?**

Parsing at the edge is `[R:parse-dont-validate]`.
