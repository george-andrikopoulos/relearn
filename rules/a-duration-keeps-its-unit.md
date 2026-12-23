+++
tag = "R:a-duration-keeps-its-unit"
title = "Keep a length of time in time.Duration, and put the unit in the name of every bare number"
error_class = "Passing a time as a bare integer whose unit is known only from memory, so that seconds, milliseconds and nanoseconds are compared or multiplied as if they were the same"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits minio 67bd71b7; mimir 73ca8087; thanos 715e1604; nomad fe65d8050 -- read 2026-12-23"
status = { kind = "partial", by = "type:time.Duration + type:held.Period + lint:relearnvet/timeunit", uncovered = "whether the unit named where the number comes in is the unit of the sender", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four Go projects had fixed it. In minio a time was stored in nanoseconds in one place and in seconds in another, so a disconnected node counted as online."
+++

```go
step := req.GetStep()                      // int64; milliseconds, and nothing here says so
d := time.Duration(step) * time.Second     // 60000 becomes 16h40m0s and not 1m0s

func (r Request) Step() time.Duration {    // the unit is named once, where the number comes in
	return time.Duration(r.stepMillis) * time.Millisecond
}
```

* **Convert at the edge, once**, and pass `time.Duration` and `time.Time` inside the program.
* **Name the unit wherever a number must stay**: `stepMillis`, `expires_at_unix`, `timeout_seconds`. That
  covers a field on the wire, an atomic, a database column and a constant.
* **Write the atomic through one function.** minio stored `UnixNano()` in one place and `Unix()` in another. A
  type with `Store(time.Time)` and `Load() time.Time` leaves one unit.
* **`GetNanos()` of a protobuf timestamp is not the time.** It is the part below one second. nomad used it.
  Call `AsTime()`.
* **`encoding/json` writes a `Duration` as nanoseconds.** `{"Timeout":30}` was read as 30ns, and `"30s"` was an
  error. Give a setting its own type with `UnmarshalText` that calls `time.ParseDuration`.
* **Test with a value for which a wrong unit gives a wrong answer.** Zero fits every unit.

Failure-mode check, for each integer that holds a time: **which line says its unit, and does the other side
agree?**

The wrap in `time.Duration(n) * time.Second` is `[R:an-integer-conversion-wraps-silently]`.
