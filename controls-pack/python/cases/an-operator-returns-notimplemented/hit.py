from __future__ import annotations


class Money:
    def __init__(self, value: int) -> None:
        self.value = value

    def __hash__(self) -> int:
        return hash(self.value)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Money):
            return False  # HIT typed:operator-answers-for-stranger
        return self.value == other.value

    def __ne__(self, other: object) -> bool:
        return not self.__eq__(other)  # HIT typed:not-implemented-tested

    def __lt__(self, other: Money) -> bool:  # HIT typed:operator-reads-a-stranger
        return self.value < other.value

    def __or__(self, other: object) -> Money:
        raise NotImplemented  # HIT ruff:F901

    def __add__(self, other: object) -> Money:
        if isinstance(other, Money):
            return Money(self.value + other.value)
        raise NotImplementedError("add")  # HIT typed:operator-answers-for-stranger

    def __sub__(self, other: object) -> Money:
        if not isinstance(other, Money):
            raise TypeError("sub")  # HIT typed:operator-answers-for-stranger
        return Money(self.value - other.value)


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __hash__(self) -> int:
        return hash(self.x)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point) and self.x == other.x  # HIT typed:operator-answers-for-stranger

    def __lt__(self, other: object) -> bool:
        return isinstance(other, Point) and self.x < other.x  # HIT typed:operator-answers-for-stranger


class Size:
    def __init__(self, n: int) -> None:
        self.n = n

    def __hash__(self) -> int:
        return hash(self.n)

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Size):
            return self.n == other.n
        return False  # HIT typed:operator-answers-for-stranger


class Tag:
    def __init__(self, name: str) -> None:
        self.name = name

    def __hash__(self) -> int:
        return hash(self.name)

    def __eq__(self, other: object) -> bool:
        return self.name == str(other)  # MISSED it answers for every type, and asks for none
