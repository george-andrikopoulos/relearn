import json
from dataclasses import dataclass
from datetime import timedelta


@dataclass(frozen=True, slots=True)
class Order:
    qty: int | None


def ship(order: Order, qty: int | None = None, xs: list[int] | None = None, wait: timedelta | None = None) -> int:
    qty = qty or 10  # HIT typed:truth-of-optional
    if not xs:  # HIT typed:truth-of-optional
        xs = [1]
    if order.qty and qty > 1:  # HIT typed:truth-of-optional
        return 0
    if qty is 257:  # HIT ruff:F632 typed:is-on-value
        return 0
    if xs == None:  # HIT ruff:E711
        return 1
    n = 1 if wait else 2  # HIT typed:truth-of-optional
    return n


def flag(verify: bool | None = None) -> bool:
    return verify or True  # HIT typed:truth-of-optional-bool


limits = {"max": 0}
print(limits.get("max") or 10)  # HIT typed:truth-of-optional
print([x for x in (0, None, 1) if x])  # HIT typed:truth-of-optional
print(json.loads("0") or 10)  # HIT typed:truth-of-unknown


def first[T](x: T | None, y: T) -> T:
    return x or y  # HIT typed:truth-of-optional


quantities: list[int | None] = [0, None]
print(list(filter(None, quantities)))  # HIT typed:truth-of-optional
print(all(quantities))  # HIT typed:truth-of-optional


def absent_is_zero(retries: int = 0) -> int:
    return retries or 3  # MISSED here zero itself means absent: R:no-sentinel-values
