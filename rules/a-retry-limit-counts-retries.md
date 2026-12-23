+++
tag = "R:a-retry-limit-counts-retries"
title = "Make one first attempt and then loop over the retries, so that the limit means what its name says"
error_class = "Counting attempts against a setting that is called retries, or testing the count before instead of after the step, so that the program tries once too few or once too many"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits franz-go d0cb921; rqlite 18bf670; cpython e64395e8eb; authentik aa209efa9 -- read 2026-12-23"
status = { kind = "partial", by = "pack-test:heldtest.CountsRetries", uncovered = "a retry loop without such a test, and one word for attempts in setting, log and documentation", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Two Go projects, CPython and authentik had fixed it. In franz-go a limit of one retry gave no retry at all."
+++

```go
func try(retries int, f func() error) error {
	err := f()                       // the attempt that is always made
	for range retries {              // and then the retries
		if err == nil { return nil }
		err = f()
	}
	return err
}
```

| retries | calls with `tries++` and `tries >= retries` | calls here |
|---|---|---|
| 0 | 1 | 1 |
| 1 | **1** | 2 |
| 3 | **3** | 4 |

Run on Go 1.27.

* **Write the first attempt outside the loop.** Then no comparison is left to get wrong.
* **Choose one word and keep it.** "Attempts" includes the first and "retries" does not. Use the same word in
  the setting, the variable, the log line and the documentation.
* **Give "for ever" and "never" their own values** (`[R:no-sentinel-values]`). A limit of 0 is read both ways.
* **Do not sleep after the last attempt.**
* **Test the number of calls** for a limit of 0, 1 and 3, with a function that always fails, and for one that
  succeeds on the last try.

Failure-mode check: **with the limit set to 1, how often does the other side see the request?**

How long to wait between them is `[R:a-wait-is-capped-before-it-grows]`.
