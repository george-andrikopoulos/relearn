+++
tag = "R:an-interval-catches-up-in-a-burst"
title = "An interval makes up missed ticks at once, so choose its missed-tick behaviour"
error_class = "Using `tokio::time::interval` with its default for polling, flushing or heartbeats, so that after one slow turn or a suspended machine it fires all the missed ticks back to back, against a system that was already slow"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[tokio::time::interval,tokio::time::interval_at]", uncovered = "many instances that all call on the same second, and a `sleep` used as an interval", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, after a stall of 105 ms a 20 ms interval ticked five times within the same millisecond; with `Delay` and `Skip` it did not."
+++

```rust
let mut every = tokio::time::interval(POLL_EVERY);
every.set_missed_tick_behavior(MissedTickBehavior::Delay);
loop {
    every.tick().await;
    poll().await;
}
```

The default is `Burst`: the interval owes one tick per period, and pays its debt immediately. That is
right for counting periods, and wrong for calling anyone.

* **`Delay`** waits a whole period after a late tick. Use it for polling and for retries.
* **`Skip`** drops the missed ticks and keeps the original rhythm. Use it for work that belongs to
  the clock, such as one sample on each second.
* **`Burst`** is a choice as well, so write it down where it is meant.
* **The first tick is immediate.** Call `tick()` once before the loop, or use `interval_at`, if the
  first turn should come after a period.
* **A `sleep` at the end of the loop is not an interval**: its period is the delay plus the work.
* **Spread many instances out** with a random first delay, or all of them call on the same second.

Failure-mode check, for each interval: **after ten missed periods, what does the next second look
like to whoever is called?**
