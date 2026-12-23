import itertools
from collections.abc import Collection, Iterable, Sequence


def ratio(xs: Sequence[int]) -> float:
    return sum(xs) / len(xs)


ratio(x for x in [1, 2])  # HIT mypy:arg-type


def twice(xs: Iterable[int]) -> int:
    if not all(x > 0 for x in xs):
        raise ValueError
    return sum(xs)  # HIT typed:iterator-read-twice


def local() -> int:
    rows = (int(x) for x in "12")
    if any(rows):
        print("some")
    return sum(rows)  # HIT typed:iterator-read-twice


def nested(names: Collection[str]) -> None:
    numbers = map(int, names)
    for name in names:
        for n in numbers:  # HIT typed:iterator-read-twice
            print(name, n)


for _, group in itertools.groupby([1, 1, 2]):
    print(list(group))
    print(list(group))  # HIT ruff:B031 typed:iterator-read-twice


class Rows:
    def __init__(self) -> None:
        self.rows = iter([1, 2])

    def total(self) -> int:
        print(list(self.rows))
        return sum(self.rows)  # MISSED an iterator kept in an attribute
