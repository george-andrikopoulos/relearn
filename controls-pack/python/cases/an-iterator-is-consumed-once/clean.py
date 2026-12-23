from collections.abc import Iterable, Sequence


def ratio(xs: Sequence[int]) -> float:
    return sum(xs) / len(xs)


def twice(xs: Iterable[int]) -> int:
    xs = list(xs)
    return sum(xs) if all(x > 0 for x in xs) else 0


def either(xs: Iterable[int], *, big: bool) -> int:
    if big:
        return max(xs)
    return min(xs)


def one_or_other(xs: Iterable[int], *, big: bool) -> int:
    if big:
        n = max(xs)
    else:
        n = min(xs)
    return n


ratio([x for x in range(1, 3)])
