import json
from typing import Any, NewType, cast  # HIT ruff:TID251

UserId = NewType("UserId", str)
OrderId = NewType("OrderId", str)


def get(u: UserId) -> int:
    return None  # HIT mypy:return-value


def un(x):  # HIT mypy:no-untyped-def ruff:ANN001
    return x


get(OrderId("a"))  # HIT mypy:arg-type
port = json.loads("80")  # HIT typed:any-trusted
get(json.loads("80"))  # HIT typed:any-trusted
host: str = json.loads("80")["host"]  # HIT typed:any-trusted
sure = cast(int, "80")  # MISSED here, found at the import of cast
quiet: int = "80"  # type: ignore  # HIT mypy:ignore-without-code ruff:PGH003
wide: Any = 1  # MISSED here, found at the import of Any
argued: int = "80"  # type: ignore[assignment]  # MISSED a named ignore is a decision a reviewer sees
