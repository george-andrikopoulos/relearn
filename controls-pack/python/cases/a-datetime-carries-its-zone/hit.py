from datetime import UTC, datetime, time, date  # HIT ruff:TID251

datetime.now()  # HIT ruff:DTZ005 typed:raw-datetime
datetime.utcnow()  # HIT ruff:DTZ003 typed:raw-datetime
datetime.fromtimestamp(0)  # HIT ruff:DTZ006 typed:raw-datetime
datetime(2026, 1, 1)  # HIT ruff:DTZ001 typed:raw-datetime
datetime.strptime("2026", "%Y")  # HIT ruff:DTZ007 typed:raw-datetime
datetime.fromisoformat("2026-01-01T00:00:00")  # HIT typed:raw-datetime
datetime.combine(date(2026, 1, 1), time())  # HIT typed:raw-datetime
datetime.now(UTC).replace(tzinfo=None)  # HIT typed:raw-datetime


class Row:
    created: datetime  # a driver returns what it likes here


def age(row: Row, now: datetime) -> float:
    return (now - row.created).total_seconds()  # HIT typed:raw-datetime
