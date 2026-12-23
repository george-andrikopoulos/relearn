from dataclasses import dataclass
from enum import Enum, auto
from typing import Literal, assert_never


class A(Enum):
    START = auto()
    ENABLE = auto()


@dataclass(frozen=True, slots=True)
class Stopped: ...


@dataclass(frozen=True, slots=True)
class Running:
    age: int


def f(a: A) -> None:
    match a:
        case A.START:
            print(1)
        case A.ENABLE:
            print(2)
        case _:
            assert_never(a)


def g(s: Stopped | Running) -> int | None:
    match s:
        case Stopped():
            return None
        case Running(age):
            return age
        case _:
            assert_never(s)


def h(kind: Literal["a", "b"]) -> int:
    if kind == "a":
        return 1
    elif kind == "b":
        return 2
    else:
        assert_never(kind)
