+++
tag = "R:no-sentinel-values"
title = "No sentinel values: absent states are enum variants"
error_class = "Encoding a distinct state as a magic value of an existing type (0, -1, \"\", T::zero()), so downstream logic must remember to special-case it"
home = { kind = "global" }
created = "2026-07-16"
origin = "mined"
status = { kind = "partial", by = "pack-detector:absent-becomes-a-value + pack-detector:no-sentinel-constant", uncovered = "whether an empty text, or a sentinel that arrives in data, is given its own variant", date = "2026-12-23" }
incident = "mesh-watchdog (2026-07-16): a stopped Windows service was mapped to ServiceAge::zero(); the anti-thrash gate read 0 < min_age as too-young and suppressed the restart forever -- the exact recovery the tool existed for. Every per-task review passed it; only the whole-branch review against FEATURES.md caught it. Fix: enum ServiceLiveness { Stopped, Running(ServiceAge) }."
published_incident = "A distinct state -- a service being stopped -- was encoded as the zero value of an existing numeric type. A downstream anti-thrash gate compared that zero against a minimum age, read it as too young, and suppressed forever the exact recovery the tool existed to perform. Every per-task review passed it; only a review of the whole change against the behaviour contract caught it. The fix was an enum in which the stopped state is its own variant, so no downstream reader can mistake it for an age."
+++

If "absent", "stopped" or "unknown" is a real state, make it an enum variant. A magic value of an
existing type is a state that downstream logic must remember to treat specially.

```rust
let age = if stopped { Age::ZERO } else { measured };   // a minimum-age gate reads 0 as too young
enum Liveness { Stopped, Running(Age) }                 // the gate must handle Stopped
```

* **Give each real state its own variant**, in place of a magic value such as `0`, `-1`, `""` or
  `T::zero()`. Downstream code forgets to special-case a sentinel. It cannot forget a variant the
  compiler forces it to handle.
* **Ask what a range check does with the sentinel.** If it reads the sentinel as a real quantity,
  it fails in the direction of the sentinel, not of safety.

Failure-mode check: **which value of this type means "not a value", and what forces every reader to
handle it?**
