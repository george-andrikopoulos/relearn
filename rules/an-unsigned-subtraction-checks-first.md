+++
tag = "R:an-unsigned-subtraction-checks-first"
title = "Subtract unsigned numbers with a method that says what happens below zero"
error_class = "Writing a - b on usize, u64, Duration or Instant where b can be larger, so that a debug build panics and a release build goes on with a number near the maximum"
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits diesel 3b235e08; helix 28780c87, 10f07d7e; bat 26899e3; axum 816407a; quinn b699e5c8, ec7987f8; tokio ebf61b45; sqlx 5d3787ef; zed e052127e1; nushell 31a60c7cd; h2 0189722; polars 219ba8ff7; vector bd9b87700; nextest 5721906b; rust-libp2p a753ab0a -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::arithmetic_side_effects + lint:clippy::unchecked_time_subtraction + lint:clippy::disallowed_methods[std::ops::Sub::sub,std::ops::SubAssign::sub_assign]", uncovered = "a `saturating_sub` that hides a wrong count", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Thirteen projects had fixed it. In sqlx a counter of idle connections went below zero, and the maintenance task then used a whole CPU. In axum it was a range request for an empty file."
+++

```rust
let left = width - used;                   // debug: panic; release: 18446744073709551612
let left = width.saturating_sub(used);     // nothing left is a normal case
let start = len.checked_sub(suffix).ok_or(Error::Range { len, suffix })?;   // it is an error
```

The first line was run on Rust 1.96 with 1 and 5. The debug build stopped with `attempt to subtract with
overflow`, and the release build printed the number above.

* **Choose by meaning.** `saturating_sub` where zero is the right answer, `checked_sub` where it is an error,
  `abs_diff` for a distance.
* **Look first at the empty case**: `len - 1`, `rows - 1`, `index - 1` on the first line. Use `last()`,
  `split_last()` or `checked_sub(1)`.
* **Do not hide a wrong count.** If a counter must never go below zero, `saturating_sub` covers the bug. Find
  the second decrement, or the one that came too early.
* **`Instant - Duration` panics**, in release as well. Use `checked_sub`.
* **Set `overflow-checks = true` under `[profile.release]`** unless a measurement says no. A panic with a line
  number is better than a wrong number.
* **Turn on `clippy::arithmetic_side_effects` and `clippy::unchecked_time_subtraction`.** Both are off by
  default. The first reports bare `-` and `+` everywhere, so begin with the crates that read outside data.
* **Give a width or a balance its own type** without `Sub`, and one method, `left_after`. A bare `-` then does
  not compile (E0369).

Failure-mode check, for each minus: **what if the right side is larger by one?**

The other end, where a signed number has no positive form, is `[R:the-lowest-integer-has-no-positive]`.
For input from outside, see `[R:bytes-from-outside-never-reach-a-panic]`. Go wraps with no panic in any build:
`[R:an-integer-conversion-wraps-silently]`.
