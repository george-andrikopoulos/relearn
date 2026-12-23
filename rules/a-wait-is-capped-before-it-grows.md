+++
tag = "R:a-wait-is-capped-before-it-grows"
title = "Cap a timeout or a backoff before the arithmetic that can overflow it"
error_class = "Multiplying, shifting or adding a duration and comparing it with the limit afterwards, so that a long outage or a hostile value makes it negative, and the wait becomes a tight loop or a crash"
home = { kind = "global" }
created = "2026-12-23"
origin = "codified"
source = "Commits nomad f00bff09f; consul 9a9040082; grpc-go cfb96008; prometheus ba860bfd0; go-redis 94f0b7c; tokio 5d5ca118, 13d4800f, 483e4b9e; reqwest ea3d9ca; tonic 6e7619e; rust-libp2p 2d8497b2, c1127039; hickory-dns 90c71b40; hyper dcdd6d10; tikv a3860711c -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Backoff + lint:clippy::arithmetic_side_effects + lint:clippy::disallowed_methods[std::thread::sleep]", uncovered = "whether a timer that takes a plain duration was given a capped one", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Ten Go and Rust projects had fixed it. In Go 1.27 a base of 100 ms was negative at the 37th doubling, and a negative timer fired at once. In Rust 1.96 the same sums ended in a panic."
+++

The limit looks as if it protects you, and it is tested one step too late. The bug appears only after
many failures in a row, which is when a tight loop does the most harm.

| 100 ms, doubled | 36 times | 37 times | 64 times |
|---|---|---|---|
| Go, `base << n` | 1 908 874 hours | **-1 306 346 hours** | **0** |

```go
func wait(attempt uint) time.Duration {
	d := min(base, maxWait)
	for range attempt {
		if d > maxWait/2 { return maxWait }   // the test comes before the growth
		d *= 2
	}
	return d
}
```

```rust
(0..attempt.min(127)).fold(base.min(MAX_WAIT), |d, _| d.saturating_mul(2).min(MAX_WAIT))
```

* **Test the limit before each step, or use arithmetic that stops at the top.** Then stop counting attempts
  as well. A test after the doubling is too late when "no limit" is written as the largest number: the first
  version of the example above then waited -1 306 346 hours at attempt 37, and a property test found it.
* **`base.saturating_mul(2u32.saturating_pow(n))` stops too early.** The factor ends near 2^32, so a base of
  1 ns never waited longer than 4.3 s under a limit of 30 s.
* **Refuse a base of zero.** It never grows, and the Go loop then makes every one of its `attempt` turns.
* **Refuse a duration from outside before you convert it**: a TTL, a header, a query value. In Go,
  `time.Duration(seconds) * time.Second` wraps without a word.
* **A float needs a test that NaN fails.** `NaN < 0` and `NaN > max` are both false. In Rust use
  `Duration::try_from_secs_f64`; the plain form panics.
* **Rust panics on `Instant + Duration`, `SystemTime + Duration` and `Duration` multiplication.** fd did for a
  date on its command line (5becb9d), and wasmtime for a setting (bce00ac86). Use `checked_add` and
  `saturating_mul`. "For ever" is `None`, not `Duration::MAX`.
* **Subtract times so that zero is the floor**: `saturating_duration_since`. A clock can go backwards.
* **Test attempts 0, 1, 40, 64 and the largest integer**, each with a small limit and with the largest one.
  The law to check is `min(first * 2^n, limit)`, computed with big numbers.

Failure-mode check: **what does this wait at the thousandth attempt, and what does a peer have to send to
make it zero?**

The general Go case is `[R:an-integer-conversion-wraps-silently]`. Saying "no limit" with a type and not a
large number is `[R:no-sentinel-values]`.
