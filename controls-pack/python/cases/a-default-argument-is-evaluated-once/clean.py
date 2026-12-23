from dataclasses import dataclass, field

LIMIT = 10


def a(tags: list[str] | None = None, limit: int = LIMIT) -> list[str]:
    return ([] if tags is None else tags)[:limit]


@dataclass(frozen=True, slots=True)
class R:
    names: tuple[str, ...] = field(default=())
