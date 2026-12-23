+++
tag = "R:make-illegal-states-unrepresentable"
title = "Make illegal states unrepresentable"
error_class = "Designing types that allow contradictory states, such as a bool beside an Option that can disagree, so the logic must guard what the type could have forbidden"
home = { kind = "global" }
created = "2026-07-16"
origin = "mined"
status = { kind = "partial", by = "pack-test:flag-beside-its-option", uncovered = "whether two fields can contradict each other when their names do not show it", date = "2026-12-23" }
incident = "The foundation of the type-driven discipline; the recurring class is a type that admits states the logic must remember to guard. Its corollary, R:no-sentinel-values, was realized concretely by the mesh-watchdog incident (2026-07-16), where a stopped service mapped to a zero sentinel suppressed the recovery the tool existed for."
published_incident = "The recurring class is a type that admits states the surrounding logic must remember to guard, so every guard is a place the next reader can forget. Its sharpest instance was a service's stopped state encoded as a zero value of an existing numeric type: a downstream gate read that zero as an ordinary measurement, compared it against a minimum, and suppressed forever the recovery the system existed to perform."
+++

```rust
struct Job { running: bool, pid: Option<u32> }   // running: false, pid: Some(7) -- which is true?

enum Job { Stopped, Running { pid: u32 } }       // a pid exists exactly when the job runs
```

* **Design the types before the logic.** Every state the program can be in is one value of one
  type.
* **Use a sum type in place of flags.** One enum variant per state replaces a bool and the fields
  that go with it.
* **Redesign until no two fields can disagree.** One way is a single value that holds both facts.
* **Give an absent or stopped state its own variant** (`[R:no-sentinel-values]`). A magic value
  such as 0 is a state that the surrounding logic must remember to treat specially.

Failure-mode check: **which combination of these fields means nothing, and what stops the code
building it?**
