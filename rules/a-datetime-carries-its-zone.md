+++
tag = "R:a-datetime-carries-its-zone"
title = "An instant is an aware datetime in UTC, and naive datetimes never meet aware ones"
error_class = "Using naive datetimes -- `datetime.now()`, `datetime.utcnow()`, `fromtimestamp()` without `tz`, a parsed string with no offset -- for instants, so the same value means local time on one machine and UTC on another, `utcnow().timestamp()` is read as local time and shifted by the machine's offset, a comparison between naive and aware values raises TypeError on a path tests did not reach, and arithmetic across a daylight-saving change is off by an hour"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
source = "Commits celery ee90bed1, 2fa4aa28; airflow ae17954591, b2d1d8183d; redis-py 4ed8aba; tornado 88664396 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:lib.instant.Instant + lint:ruff:TID251[datetime.datetime] + lint:typed:raw-datetime", uncovered = "a naive value that a library or a database driver returns", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. The standard library's own UTC functions were the trap: `utcnow()` returned a naive value holding UTC digits that every later operation read as local time, and it took until 3.12 for the language to deprecate it. A rule is warranted where the obvious name does the wrong thing."
+++

A naive `datetime` carries no time zone: it is a wall-clock reading with no statement of whose
wall. Python interprets it as **local time** wherever an interpretation is needed —
`.timestamp()`, `.astimezone()` — so its meaning depends on the machine it runs on.

```python
datetime.utcnow().timestamp()          # read as local time: wrong by the UTC offset
datetime.now(timezone.utc).timestamp() # aware: correct on every machine
```

`datetime.utcnow()` and `utcfromtimestamp()` are the trap by name. They return a naive value
holding UTC digits, which every later operation assumes is local; both are deprecated since
3.12 for that reason.

* **Instants are aware, and in UTC**: `datetime.now(timezone.utc)`,
  `datetime.fromtimestamp(ts, tz=timezone.utc)`. Store and transmit them in UTC, or as ISO 8601
  with an explicit offset.
* **Convert to a zone at the edge** — for display, or for a rule that is genuinely local, such
  as an opening time in a named city — with `zoneinfo.ZoneInfo` (3.9+). Do arithmetic in UTC:
  "one day later" across a daylight-saving change is 23 or 25 hours of local time, and which
  of the two was meant is a decision, not an accident of the representation. Python itself adds and
  subtracts wall-clock time when both values have the same `ZoneInfo`, so across that change the
  difference is an hour off the time that passed.
* **Ship the `tzdata` package** with a program that uses `ZoneInfo`. Windows has no zone database, and
  `ZoneInfo("Europe/London")` raises `ZoneInfoNotFoundError` there.
* **Run one test with `TZ` set to a zone that has an offset.** On a UTC machine, and in Britain in
  winter, `utcnow().timestamp()` is right. In New York it was wrong by 18,000 seconds.
* **Parse at the boundary into an aware value, or refuse.** A timestamp string with no offset
  is ambiguous; decide its zone once, attach it, and reject naive values past that point.
  Mixing the two kinds fails only where they meet — `<` raises `TypeError` — and that is often
  a branch tests never reach. `==` does not even fail: a naive and an aware value are never equal.
* **Durations are measured with `time.monotonic()`**, never by subtracting wall-clock
  readings, which jump when the clock is corrected.

ruff's `DTZ` family flags `now()`, `utcnow()`, `fromtimestamp()`, `strptime()`, a constructor without
`tzinfo` and `date.today()`. It says nothing about `fromisoformat()` on a string without an offset,
`combine()` or `.replace(tzinfo=None)`, so the check at the boundary stays yours.

Failure-mode check, for every datetime: **which zone is this in, and where does the value
itself say so?** If only a variable name or a comment says so, the value does not.
