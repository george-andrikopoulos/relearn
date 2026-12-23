from enum import Enum, auto
from typing import Literal, assert_never


class A(Enum):
    START = auto()
    ENABLE = auto()
    NEW = auto()


def new_member(a: A) -> None:
    match a:
        case A.START:
            print(1)
        case A.ENABLE:
            print(2)
        case _:
            assert_never(a)  # HIT mypy:arg-type


def no_default(a: A) -> None:
    match a:  # HIT mypy:exhaustive-match
        case A.START:
            print(1)
        case A.ENABLE:
            print(2)


def swallowed(a: A) -> None:
    match a:
        case A.START:
            print(1)
        case _:  # HIT typed:forgotten-case
            print(2)


def chain(a: A) -> None:
    if a is A.START:  # HIT typed:forgotten-case
        print(1)
    elif a is A.ENABLE:
        print(2)


def strings(state: str) -> None:
    if state == "start":  # HIT typed:string-state
        print(1)
    elif state == "stop":
        print(2)


def push(name: str, force: bool) -> None:  # HIT ruff:FBT001
    print(name, force)


push("a", True)  # HIT ruff:FBT003


def one_test(kind: Literal["a", "b"], state: str) -> str:
    if state == "start":  # MISSED one comparison is not a chain
        return "x"
    table = {"a": "1"}
    return table.get(kind, "")  # MISSED a table with a default
