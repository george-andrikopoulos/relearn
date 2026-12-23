"""R:a-string-is-a-list-of-letters: an annotation that a bare string does not fit."""

from __future__ import annotations

from collections.abc import Iterator
from typing import Protocol, overload


class SequenceNotStr[T_co](Protocol):
    """A list, a tuple, any Sequence. Not str: `str.__contains__` takes only a str, and this one takes anything."""

    @overload
    def __getitem__(self, index: int, /) -> T_co: ...
    @overload
    def __getitem__(self, index: slice, /) -> SequenceNotStr[T_co]: ...
    def __contains__(self, value: object, /) -> bool: ...
    def __len__(self) -> int: ...
    def __iter__(self) -> Iterator[T_co]: ...


def several(values: object) -> tuple[str, ...]:
    """Parse a value no checker saw, such as a setting: several strings. One bare string is refused by name."""
    if isinstance(values, (list, tuple, set, frozenset)) and all(isinstance(v, str) for v in values):
        return tuple(str(v) for v in values)
    raise TypeError(f"expected several strings, got {values!r}")
