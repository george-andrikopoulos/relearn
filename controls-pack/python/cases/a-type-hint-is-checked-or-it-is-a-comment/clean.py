import json
from typing import NewType

UserId = NewType("UserId", str)


def get(u: UserId) -> int:
    return len(u)


def port(text: str) -> int:
    n: object = json.loads(text)
    if not isinstance(n, int):
        raise TypeError(text)
    if not 1 <= n <= 65535:
        raise ValueError(text)
    return n


print(get(UserId("a")), port("80"))
