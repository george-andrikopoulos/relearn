+++
tag = "R:a-spawned-task-loses-its-context"
title = "A spawned task inherits neither the tracing span nor the task-locals, so pass them on"
error_class = "Spawning work from a request and expecting its log lines to carry the request's span, or its task-local values to be there, when a new task starts with neither"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::await_holding_invalid_type[tracing::span::Entered,tracing::span::EnteredSpan] + type:held::tasks::Tasks::spawn", uncovered = "a thread or blocking closure, which starts with no span", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, inside a span named `req` the current span in a spawned task was none, and a task-local set by the caller was missing."
+++

```rust
use tracing::Instrument;

let span = tracing::info_span!("send_receipt", %order_id);
tasks.spawn(send_receipt(order_id).instrument(span));
```

Without `.instrument`, the lines are written, and nothing links them to the request. That is noticed
during an incident, when they are needed.

* **Instrument at the spawn.** Use `.in_current_span()` for work that is part of the request, and a
  new span that names the task for work that outlives it.
* **Never hold `span.enter()` across an `.await`.** The guard stays entered while other tasks run on
  the thread, and their lines get this span. Use `.instrument`, or `#[instrument]` on the function.
* **`#[instrument]` records every argument** unless told `skip(..)`. Skip secrets and large values.
* **Pass what the work needs as arguments**: the user, the tenant, the deadline. A task-local is
  invisible in the signature, so its absence is found at run time.
* **Blocking closures and new threads lose both as well.** Enter the span inside the closure, where
  there is no `.await`.

Failure-mode check, for each `spawn`: **from one log line of this task, can the request that caused it
be found?**
