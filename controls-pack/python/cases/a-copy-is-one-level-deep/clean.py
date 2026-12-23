import copy
from collections.abc import Sequence


def smallest(xs: Sequence[int]) -> int:
    return sorted(xs)[0]


def fill(xs: list[int]) -> None:
    xs.append(1)


def renamed(row: dict[str, int]) -> dict[str, int]:
    row = dict(row)
    row["b"] = row.pop("a")
    return row


zeros = [0] * 3
grid = [[0] * 3 for _ in range(3)]
base = {"limits": {"max": 10}}
one = copy.deepcopy(base)
two = {"a": 1}.copy()
