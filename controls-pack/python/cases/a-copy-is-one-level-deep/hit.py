import copy
from collections.abc import Mapping, Sequence


def ordered(xs: Sequence[int], cfg: Mapping[str, int]) -> Sequence[int]:
    xs.sort()  # HIT mypy:attr-defined
    cfg["a"] = 1  # HIT mypy:index
    return xs


def smallest(xs: list[int]) -> int:
    xs.sort()  # HIT typed:mutates-argument
    return xs[0]


def renamed(row: dict[str, int]) -> dict[str, int]:
    row["b"] = row.pop("a")  # HIT typed:mutates-argument
    return row


grid = [[0] * 3] * 3  # HIT typed:repeated-mutable
rows = [dict[str, int]()] * 3  # HIT typed:repeated-mutable
seen = dict.fromkeys(["a", "b"], [0])  # HIT ruff:RUF024
base = {"limits": {"max": 10}}
one = base.copy()  # HIT typed:shallow-copy-of-nested
two = copy.copy(base)  # HIT typed:shallow-copy-of-nested


class Config:
    def __init__(self) -> None:
        self.hosts = ["a"]


default = Config()
mine = default  # MISSED assignment of an object with mutable attributes
mine.hosts.append("b")  # MISSED
