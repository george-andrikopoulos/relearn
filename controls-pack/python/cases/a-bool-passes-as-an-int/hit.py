import json
import numbers


def port_of(document: dict[str, object]) -> int:
    port = document["port"]
    if isinstance(port, int) and 0 < port < 65536:  # HIT typed:true-passes-as-int
        return port
    raise ValueError("port")


def scaled(value: object) -> float:
    if not isinstance(value, (int, float)):  # HIT typed:true-passes-as-int
        raise TypeError(f"a number, not {type(value).__name__}")
    return value * 2


def level(value: int | bool | str) -> str:
    match value:
        case int():  # HIT typed:true-passes-as-int
            return "number"
        case str():
            return "text"


def is_numeric(text: str) -> bool:
    found: object = json.loads(text)
    return isinstance(found, numbers.Number)  # HIT typed:true-passes-as-int


def converted(document: dict[str, str | bool]) -> int:
    return int(document["port"])  # MISSED a conversion makes 1 of True, and int() is asked of nobody
