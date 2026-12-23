from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class Port:
    value: int

    def __post_init__(self) -> None:
        if not 1 <= self.value <= 65535:
            raise ValueError(f"port out of range: {self.value}")


@dataclass(frozen=True, slots=True)
class Route:
    hops: tuple[Port, ...]


print({Route((Port(80),))})
