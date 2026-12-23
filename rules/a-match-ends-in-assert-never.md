+++
tag = "R:a-match-ends-in-assert-never"
title = "A closed set of states is an Enum or a Literal, and every branch over it ends in assert_never"
error_class = "Representing a closed set of states as strings, booleans or integer codes and branching on them with if/elif chains that fall through silently -- so a misspelt state is a valid string, a state added later takes the default branch in every function that never mentions it, and two booleans encode four combinations of which three are meaningful"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "compiler:mypy:exhaustive-match + lint:typed:forgotten-case + lint:typed:string-state", uncovered = "a lookup in a table with a default, and one comparison that stands alone", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. Rust's exhaustive match and Java's sealed switch make an unhandled state a compile error; Python reaches the same guarantee only through a type checker and one idiom, and without the idiom a new state is handled by whatever the final else happens to do."
+++

Name the states as a type, then make the type checker prove that every branch over it
handles all of them.

```python
class Activation(Enum):
    START = auto()
    ENABLE = auto()
    DEPLOY_ONLY = auto()

def apply(a: Activation) -> None:
    match a:
        case Activation.START: ...
        case Activation.ENABLE: ...
        case Activation.DEPLOY_ONLY: ...
        case _:
            assert_never(a)
```

`typing.assert_never` (3.11; `typing_extensions` before) takes an argument of type `Never`.
When every member is handled, the checker has narrowed `a` to `Never` and the call
type-checks. Add a member to `Activation` and every `match` that does not handle it becomes a
**type error at the gate**, naming the function — the guarantee Rust's exhaustive `match` and
Java's sealed switch give (`[R:seal-the-alternatives]`). At runtime it raises, so a value that
slips past the checker fails loudly instead of taking an arbitrary branch; it is a function
call, not an `assert` statement, so `-O` does not remove it. Pyright can also report a
non-exhaustive `match` directly, with `reportMatchNotExhaustive`, and mypy with
`enable_error_code = ["exhaustive-match"]`. Neither is on under `mypy --strict` or in pyright's default.

* **`Enum` for states the program owns; `Literal["a", "b"]` for a closed set of strings at a
  boundary** — a JSON field, a CLI choice — which narrows the same way and costs nothing at
  runtime.
* **Never a bare `bool` for a named state** (`[R:make-illegal-states-unrepresentable]`):
  `push(force=True)` is a guess at the call site, `push(force=Force.YES)` is not, and a third
  option later is an addition rather than a redesign.
* **States carrying different data are a union of dataclasses** — `Pending | Running |
  Failed` — matched with class patterns and closed by the same `assert_never`. That is the
  Python spelling of an enum with payloads, and it is how "a stopped service has no age"
  stays unrepresentable instead of becoming an age of zero (`[R:no-sentinel-values]`).

The guarantee exists only while the checker runs in the gate
(`[R:a-type-hint-is-checked-or-it-is-a-comment]`); without it, `assert_never` is an error
discovered in production.

Failure-mode check: **if a member is added tomorrow, which functions fail to type-check — and
are they all of the ones that branch on it?**
