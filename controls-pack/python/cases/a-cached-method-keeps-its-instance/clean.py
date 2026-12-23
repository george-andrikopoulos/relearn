from collections.abc import Callable
from functools import cache, cached_property, lru_cache


@lru_cache(maxsize=128)
def double(n: int) -> int:
    return 2 * n


@cache
def settings() -> str:
    return "read once"


class Report:
    def __init__(self, rows: tuple[int, ...]) -> None:
        self.rows = rows
        self.total: Callable[[int], int] = lru_cache(128)(self._total)

    def _total(self, n: int) -> int:
        return n + len(self.rows)

    @cached_property
    def first(self) -> int:
        return self.rows[0]
