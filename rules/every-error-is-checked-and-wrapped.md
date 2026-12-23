+++
tag = "R:every-error-is-checked-and-wrapped"
title = "Every error is checked, wrapped with `%w` and context, and matched with errors.Is or errors.As"
error_class = "Discarding an error with `_` or by not assigning it, returning it bare so the caller sees 'file not found' with no idea which file or why, wrapping with `%v` so the original can no longer be matched, or comparing errors by `==` or by their message string -- so a failure is lost, logged twice, or reported with no path back to its cause, and a handler stops matching the day a library wraps its errors"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
source = "Commits cockroach 2c0f584e05; temporal de1164621; consul 11e7a0d54; minio dc888659; cilium 34c3f3aaf2; vault 912a9e06d -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:errcheck + lint:wrapcheck + lint:errorlint", uncovered = "whether the added context tells the reader which step failed and on what", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Go makes every failure a value the caller must deal with, which makes discarding it a one-character edit -- an underscore -- and makes the bare `return err` the shortest correct-looking line in any function; both pass the compiler."
+++

```go
cfg, err := os.ReadFile(path)
if err != nil {
    return Config{}, fmt.Errorf("read config %s: %w", path, err)
}
```

* **Check every error.** `_ = f.Close()` and a call whose error result is never assigned are
  both a decision to lose a failure. `errcheck` reports the second. It reports `_ =` only with
  `check-blank: true`, which is off by default. Where ignoring is genuinely right, say why on that line.
* **Assign to the `err` that is returned.** `:=` in an inner block or a closure makes a second `err`, and the
  outer one stays `nil`. In cockroach a `sync.Once` lost a failed installation this way. Declare the other
  results first and use `=`. `govet`'s `shadow` reports it. It is off by default.
* **Wrap with context, using `%w`.** The message adds what this layer knows — the path, the ID,
  the operation — and `%w` keeps the original inside it. `%v` flattens it to text, and every
  `errors.Is` above that point stops matching.
* **Match with `errors.Is` and `errors.As`**, never `err == ErrX` on a value that may be
  wrapped, and never `strings.Contains(err.Error(), ...)`. A message is for people; it changes
  without notice.
* **Handle or return, not both.** Logging an error and then returning it reports one failure
  once per layer. The layer that decides what happens next logs it.
* **Errors a caller must branch on are declared**: a sentinel `var ErrNotFound = errors.New(...)`
  for an identity, or a struct type carrying the fields, matched with `errors.As`
  (`[R:errors-name-what-failed]`). `errors.Join` (1.20+) combines several.

`[R:catch-only-what-you-can-handle]` and `[R:exceptions-name-what-failed]` are the Python and
Java forms.

Failure-mode check, for every error this function receives: **if it happens in production, does
the log line say which input, at which layer, caused it?**
