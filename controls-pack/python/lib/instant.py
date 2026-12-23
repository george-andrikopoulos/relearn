"""R:a-datetime-carries-its-zone: the only file that touches datetime.datetime."""

from __future__ import annotations

from dataclasses import dataclass
from datetime import UTC, datetime, timedelta
from zoneinfo import ZoneInfo


class NoZone(ValueError):
    """The text or value has no offset, so it names no instant."""


@dataclass(frozen=True, slots=True, order=True)
class Instant:
    """A point in time. It is aware and in UTC, because no other one can be built."""

    _utc: datetime

    def __post_init__(self) -> None:
        if self._utc.utcoffset() is None:
            raise NoZone(self._utc.isoformat())
        object.__setattr__(self, "_utc", self._utc.astimezone(UTC))

    @classmethod
    def now(cls) -> Instant:
        return cls(datetime.now(UTC))

    @classmethod
    def parse(cls, text: str) -> Instant:
        """ISO 8601 with an offset. Without one it raises NoZone."""
        return cls(datetime.fromisoformat(text))

    @classmethod
    def from_timestamp(cls, seconds: float) -> Instant:
        return cls(datetime.fromtimestamp(seconds, UTC))

    @classmethod
    def local(cls, zone: ZoneInfo, year: int, month: int, day: int, hour: int = 0, minute: int = 0) -> Instant:
        """The reading of a clock on a wall in `zone`."""
        return cls(datetime(year, month, day, hour, minute, tzinfo=zone))

    def timestamp(self) -> float:
        return self._utc.timestamp()

    def isoformat(self) -> str:
        return self._utc.isoformat()

    def show(self, zone: ZoneInfo, pattern: str = "%Y-%m-%d %H:%M") -> str:
        """Text for a person in `zone`. No datetime leaves this class, so none can be mixed with an Instant."""
        return self._utc.astimezone(zone).strftime(pattern)

    def __add__(self, elapsed: timedelta) -> Instant:
        return Instant(self._utc + elapsed)

    def __sub__(self, earlier: Instant) -> timedelta:
        """The time that passed, also across a clock change: both sides are UTC."""
        return self._utc - earlier._utc
