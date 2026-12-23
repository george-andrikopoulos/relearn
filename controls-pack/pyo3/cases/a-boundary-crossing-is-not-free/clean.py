import fast_rows


def total(rows: list[float]) -> float:
    return fast_rows.score_all(rows)


def batches(rows: list[list[float]]) -> list[float]:
    return [fast_rows.score_all(batch) for batch in rows]  # allow[native-call-per-element]: one call for each batch
