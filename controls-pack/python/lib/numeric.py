"""R:a-bool-passes-as-an-int: a number from outside. `True` is an int to isinstance, and 1 in every sum."""

from __future__ import annotations

import math


class NotANumber(TypeError):
    """A value that is no number, though Python may count it as one."""


def whole(value: object) -> int:
    """An int, and neither True nor "1" nor 1.0."""
    if type(value) is int:
        return value
    raise NotANumber(f"expected a whole number, got {type(value).__name__}")


def number(value: object) -> int | float:
    """An int or a finite float, and neither True nor text."""
    if type(value) is int or (type(value) is float and math.isfinite(value)):
        return value
    raise NotANumber(f"expected a finite number, got {type(value).__name__}")
