from lib.numeric import whole


def port_of(document: dict[str, object]) -> int:
    port = whole(document["port"])
    if 0 < port < 65536:
        return port
    raise ValueError("port")


def scaled(value: object) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise TypeError("a number")
    return value * 2


def level(value: object) -> str:
    match value:
        case bool():
            return "switch"
        case int():
            return "number"
        case str():
            return "text"
        case _:
            return "other"


def exact(value: object) -> bool:
    return type(value) is int


def narrowed(value: float | str) -> str:
    return "number" if isinstance(value, float) else value
