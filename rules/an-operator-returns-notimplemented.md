+++
tag = "R:an-operator-returns-notimplemented"
title = "Return NotImplemented for a type the operator does not know"
error_class = "Returning `False` or raising an error from `__eq__`, `__lt__` or `__add__` when the other operand has an unknown type, so that Python never asks the other operand and a comparison is silently wrong or `in` fails"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits pydantic 31edf22f, a187a654; scrapy 983e6c11; django a2f8a4a6f9; rpds f378d24 -- read 2026-12-23"
status = { kind = "partial", by = "lint:typed:operator-answers-for-stranger + lint:typed:operator-reads-a-stranger + pack-test:answers_for_strangers", uncovered = "an operator that converts the other operand instead of asking for its type, in a class that no test passes", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. pydantic returned `False`, and scrapy raised `NotImplementedError`, which is a different thing with nearly the same name."
+++

`NotImplemented` means "ask the other one". Python then tries the reflected method, and only after that
gives up: `==` becomes `False` and `<` raises `TypeError`.

```python
def __eq__(self, other):
    if not isinstance(other, Money):
        return NotImplemented            # not False, and not raise NotImplementedError
    return self.value == other.value
```

With `return False` there, `Money(1) == ANY` was `False` and `ANY == Money(1)` was `True`, with `ANY` from
`unittest.mock`. In `__lt__` and `__gt__` it made `Money(1) < 3` and `Money(1) > 3` both `False`, where a
`TypeError` should have named the mistake.

* **Do it in every operator with two operands**: comparison, arithmetic, `|`, and `__iadd__`.
* **Do not raise `NotImplementedError`.** `Raises() in [1]` then failed, though `in` only asks a question.
* **Return it, do not test it.** `bool(NotImplemented)` is a `TypeError` in 3.14 and was true with a warning
  in 3.12. So `not self.__eq__(other)` is wrong. Write `not self == other`, or leave `__ne__` out.
* **With `__eq__`, define `__hash__` too** or the object cannot be hashed. A frozen dataclass writes both
  (`[R:a-value-type-is-frozen-and-validated]`).
* **Test both orders**: `a == b` and `b == a`, with a foreign type and with `ANY`.

Failure-mode check: **what does this operator return for a type that did not exist when it was written?**
