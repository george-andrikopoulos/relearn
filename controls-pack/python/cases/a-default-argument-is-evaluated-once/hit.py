from dataclasses import dataclass, field

SHARED = ["a"]


class Cfg:
    def __init__(self) -> None:
        self.items = list[str]()


def load() -> Cfg:
    return Cfg()


def a(tags: list[str] = []) -> None:  # HIT ruff:B006
    print(tags)


def b(cfg: Cfg = load()) -> None:  # HIT ruff:B008
    print(cfg)


def c(*, tags: list[str] = SHARED) -> None:  # HIT typed:shared-default
    print(tags)


@dataclass(frozen=True)
class R:
    cfg: Cfg = Cfg()  # HIT ruff:RUF009
    names: tuple[str, ...] = field(default=())


class K:
    items = list[int]([])  # HIT ruff:RUF012
    rows: list[int] = []  # HIT ruff:RUF012


DEFAULT = Cfg()


def d(cfg: Cfg = DEFAULT) -> None:  # MISSED a named object of an own mutable class
    print(cfg)
