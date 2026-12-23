from dataclasses import dataclass
from unittest.mock import ANY

from lib.runtime_checks import answers_for_strangers


@dataclass(frozen=True, order=True)
class Money:
    value: int

    def __add__(self, other: object) -> "Money":
        return Money(self.value + other.value) if isinstance(other, Money) else NotImplemented


def test_money_asks_the_other() -> None:
    assert answers_for_strangers(Money(1)) == []
    assert Money(1) == ANY
    assert ANY == Money(1)
