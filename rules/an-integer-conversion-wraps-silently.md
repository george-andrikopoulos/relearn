+++
tag = "R:an-integer-conversion-wraps-silently"
title = "Integer arithmetic and conversions wrap without error: range-check before narrowing, and size types deliberately"
error_class = "Converting between integer types -- `int32(n)`, `uint(x)`, `int(len)` from an int64 -- or doing arithmetic near a type's limit, as if Go checked overflow, when it truncates and wraps by definition -- so a large length becomes negative, a negative value becomes a huge unsigned size, a 64-bit count wraps on a 32-bit platform where `int` is 32 bits, and a bounds check performed before the conversion approves the wrong value"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:gosec/G115 + type:held.To + type:held.Add", uncovered = "a bare +, - or * that wraps, and the negation of the lowest value", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Go defines integer overflow as wrapping rather than leaving it undefined, which makes it safe for the compiler and silent for the program: a conversion between integer types always compiles, never panics, and is wrong for exactly the inputs nobody tested."
+++

Go integer arithmetic wraps on overflow, and a conversion between integer types keeps the low
bits. Neither is an error and neither panics:

```go
var n int64 = 3_000_000_000
int32(n)        // -1294967296
uint32(-1)      // compile error for a constant; for a variable, 4294967295
```

* **Range-check before narrowing**, in one function that returns an error
  (`[R:parse-wide-then-range-check]`): parse into the widest type, compare against the target's
  bounds (`math.MaxInt32`), then convert. `gosec`'s `G115` reports a narrowing conversion with
  no check.
* **Add up in a wider type than the items.** Two `uint32` weights can sum to 0. In grpc-go that made
  each share `+Inf` and a loop that never ended (609c383f).
* **Compare a length before converting or adding to it.** With `n` read from the input,
  `len(buf) < 8+n` wraps and `len(buf) < int(n)` can turn negative, so a huge length passes.
  Check `len(buf) >= 8` first, then refuse `n > uint64(len(buf)-8)`. NATS (f04c3b43) and Prometheus
  (f2c3da8ba) each shipped the wrong form.
* **`int` is 32 bits on 32-bit platforms.** Sizes and counts that can exceed 2^31 — file
  offsets, byte totals, nanosecond durations — are `int64` or `uint64` explicitly.
* **Signed for arithmetic, unsigned for bit patterns.** `uint` subtraction below zero wraps to a
  huge value, so `len(a) - len(b)` on unsigned types is a trap.
* **The lowest value stays negative.** For `math.MinInt64`, both `-n` and `n / -1` give it back unchanged, with
  no panic. Take the size as `uint64(-n)`, which is right for it too. pgx printed two minus signs (25eeda2),
  and Go's own `go/constant` had the division (af824cc606).
* **`time.Duration` is an `int64` of nanoseconds**: `time.Duration(n) * time.Second` overflows
  past about 292 years, and `time.Second * time.Duration(f)` truncates a float.
* **Where overflow must be an error**, check it: `math/bits.Add64` and `Mul64` report the carry;
  `math/big` holds unbounded integers.

Money is never a float and never an `int` that can wrap (`[R:money-is-not-a-float]`).

Failure-mode check, for every integer conversion: **what is the largest and the most negative
value that can arrive here, and does the target type hold both?**
