from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class Port:
    value: int


p = Port(1)
p.value = 2  # HIT mypy:misc
p.valeu = 3  # HIT mypy:attr-defined
Port("80")  # HIT mypy:arg-type


class Eq:  # HIT ruff:PLW1641
    def __init__(self, v: int) -> None:
        self.v = v

    def __eq__(self, o: object) -> bool:
        return isinstance(o, Eq) and self.v == o.v


@dataclass
class M:  # HIT typed:dataclass-not-frozen
    v: int


@dataclass(unsafe_hash=True)
class H:  # HIT typed:unsafe-hash
    v: int


@dataclass(frozen=True, slots=True)
class Route:
    hops: list[str]  # HIT typed:mutable-field-in-frozen


def widen(port: Port) -> None:
    object.__setattr__(port, "value", 0)  # HIT typed:frozen-defeated


def f(n: int) -> int:
    assert n > 0  # HIT ruff:S101
    return n


@dataclass(frozen=True, slots=True)
class Unchecked:
    port: int  # MISSED no check in the constructor says what a port is


server = {"host": "a", "port": "80"}  # MISSED a dict used as a record
