import fast_rows


def total(rows: list[float]) -> float:
    return sum(fast_rows.score(r) for r in rows)  # HIT typed:native-call-per-element


def each(rows: list[float]) -> None:
    for r in rows:
        print(fast_rows.score(r))  # HIT typed:native-call-per-element


def one(r: float) -> float:
    return fast_rows.score(r)


def hidden(rows: list[float]) -> list[float]:
    return [one(r) for r in rows]  # MISSED the call is one function further down
