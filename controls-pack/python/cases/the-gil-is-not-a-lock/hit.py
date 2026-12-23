import threading

from lib.guarded import Guarded

total = 0
hits = Guarded(0)
cache: dict[str, int] = {}


def add(n: int) -> None:
    global total  # HIT ruff:PLW0603
    total = total + n


class Counter:
    def __init__(self) -> None:
        self._lock = threading.Lock()  # HIT ruff:TID251
        self.n = 0

    def add(self) -> None:
        with self._lock:
            self.n += 1

    def reset(self) -> None:
        self.n = 0  # HIT typed:written-without-its-lock


hits.value += 1  # HIT mypy:attr-defined
hits += 1  # HIT mypy:operator


def look_up(key: str) -> int:
    if key not in cache:  # MISSED check, then act, on a plain dict
        cache[key] = len(key)
    return cache[key]


class Bare:
    def __init__(self) -> None:
        self.n = 0

    def add(self) -> None:
        self.n = self.n + len(cache)  # MISSED a class that has no lock at all
