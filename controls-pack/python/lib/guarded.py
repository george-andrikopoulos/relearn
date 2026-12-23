"""R:the-gil-is-not-a-lock: a value that can be reached only while its lock is held."""

from __future__ import annotations

import threading
from collections.abc import Callable


class Guarded[T]:
    """`Guarded(0)`. There is no getter and no setter, so a read and a write cannot be two steps."""

    __slots__ = ("__lock", "__value")

    def __init__(self, value: T) -> None:
        self.__lock = threading.Lock()
        self.__value = value

    def update(self, change: Callable[[T], T]) -> T:
        """Replace the value by `change(value)` in one step, and return the new one."""
        with self.__lock:
            self.__value = change(self.__value)
            return self.__value

    def read[R](self, look: Callable[[T], R]) -> R:
        """`look(value)` under the lock. Return a copy of what you need, not the value itself."""
        with self.__lock:
            return look(self.__value)
