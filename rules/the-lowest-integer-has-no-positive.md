+++
tag = "R:the-lowest-integer-has-no-positive"
title = "Take the size of a signed number with unsigned_abs or checked_abs, because the lowest one has no positive form"
error_class = "Using abs, unary minus or division on a signed integer that can be the lowest value, so that a debug build panics and a release build returns a negative size"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits typst 2df6f94; jiff a8bbd6c; time afceadc; influxdb 6f07b3f54; pgx 25eeda2; go af824cc606 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::arithmetic_side_effects + lint:clippy::disallowed_methods[R:the-lowest-integer-has-no-positive]", uncovered = "a division by the constant -1, and an abs inside a crate", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four Rust projects and two Go projects had fixed it. In jiff and time a release build made a duration with negative seconds and positive nanoseconds, which the type promises never to hold."
+++

`i64` goes from -9223372036854775808 to 9223372036854775807. The first has no partner.

| `i64::MIN` | debug | release |
|---|---|---|
| `.abs()` | panic | -9223372036854775808 |
| `-m` | panic | -9223372036854775808 |
| `m / -1` | panic | panic |

```rust
let size: u64 = m.unsigned_abs();                    // 9223372036854775808, always right
let m = m.checked_abs().ok_or(Error::TooLarge)?;     // it stays signed, and may not fit
```

Run on Rust 1.96 with the default profiles.

* **Use `unsigned_abs` when only the size matters**: a distance, a number to print, a sum.
* **Use `checked_abs`, `checked_neg`, `checked_div` and `checked_rem`** when the value stays signed and comes
  from outside.
* **Division by -1 is the second way to fail**, after division by zero. Test for both, or use `checked_div`.
* **Do not rely on the panic.** It is there only with `overflow-checks`, which release builds leave off. jiff's
  documentation promised a panic that came only in debug builds.
* **Format a number by its size and its sign apart.** pgx printed `--2562047788`.
* **Put `MIN`, `-1`, `0` and `MAX` in every test of a function on signed integers.** Name them also in a
  property test: a random `i64` is almost never `MIN`.

Failure-mode check: **what does this give for `i64::MIN`, in the release build?**

In Go `-m`, `m / -1` and a hand-written `abs` give back the negative number and never panic. The other end of
the range is `[R:an-unsigned-subtraction-checks-first]`.
