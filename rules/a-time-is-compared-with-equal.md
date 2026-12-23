+++
tag = "R:a-time-is-compared-with-equal"
title = "Compare two times with Equal, never with ==, and never as a map key"
error_class = "Comparing time.Time values with ==, != or as a map key, which also compares the location and the monotonic reading, so that the same instant counts as different"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits rclone c4531daa4; nats.go 5a64802; hugo b44b698e; VictoriaMetrics 86cf5b47e -- read 2026-12-23"
status = { kind = "partial", by = "lint:staticcheck/QF1009 + lint:relearnvet/timekey", uncovered = "a comparison through any or a type parameter, and two times of different precision", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four Go projects had fixed it. rclone refused to copy files, with the message that the source was being updated, when the time had not changed."
+++

A `time.Time` holds an instant, a location, and sometimes a monotonic reading. `==` compares all three.

```go
t := time.Now()
b, _ := json.Marshal(t)
var back time.Time
_ = json.Unmarshal(b, &back)

t == back              // false
t.Equal(back)          // true
t == t.Round(0)        // false: only the monotonic reading went
```

Run on Go 1.27.

* **Use `Equal`, `Before`, `After` or `Compare`.** Use `IsZero` for "not set".
* **Make a map key from `t.UTC().Round(0)`**, or from `t.UnixNano()` for years 1678 to 2262. Outside them, the
  zero time included, the number wraps. A lookup with `t.UTC()` missed the entry
  stored under `t`.
* **Look for hidden comparisons**: `==` on a struct that holds a time, `reflect.DeepEqual`, a generic
  `comparable`, an `any` compared with an `any`. hugo's template functions had the last one, and the first
  repair missed one function.
* **With a `*time.Time`, `==` compares addresses.** nats.go did that, and an unchanged setting was refused as a
  changed one. Test for nil, then call `Equal`.
* **Cut both sides to the same precision before you compare** with a time that went through a database or a
  file system. `Equal` compares nanoseconds.

Failure-mode check: **would this still be equal if one side had been written to a file and read back?**

Go to `time.Since` for how long something took, because it uses the monotonic reading.
