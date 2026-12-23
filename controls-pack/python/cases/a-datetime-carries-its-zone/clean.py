from datetime import timedelta
from zoneinfo import ZoneInfo

from lib.instant import Instant

start = Instant.parse("2026-03-28T12:00:00+01:00")
print(start + timedelta(days=1), Instant.now() - start, start.show(ZoneInfo("Europe/London")))
