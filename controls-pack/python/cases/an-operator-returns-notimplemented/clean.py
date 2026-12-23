from __future__ import annotations


class Money:
    def __init__(self, value: int) -> None:
        self.value = value

    def __hash__(self) -> int:
        return hash(self.value)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Money):
            return NotImplemented
        return self.value == other.value

    def __lt__(self, other: object) -> bool:
        if isinstance(other, Money):
            return self.value < other.value
        return NotImplemented

    def __add__(self, other: object) -> Money:
        if isinstance(other, int):
            return Money(self.value + other)
        if isinstance(other, Money):
            return Money(self.value + other.value)
        return NotImplemented


class Length:
    """The other operand is a Length: a TypeError about its unit is no answer about a stranger."""

    def __init__(self, size: int, unit: str) -> None:
        self.size, self.unit = size, unit

    def __add__(self, other: object) -> "Length":
        if isinstance(other, Length):
            if other.unit != self.unit:
                raise TypeError("two units")
            return Length(self.size + other.size, self.unit)
        return NotImplemented

    def __or__(self, other: object) -> "Length":
        raise TypeError("a length has no bits")
