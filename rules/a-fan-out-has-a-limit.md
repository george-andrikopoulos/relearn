+++
tag = "R:a-fan-out-has-a-limit"
title = "Work started for each item of a list has a limit on how many run at once"
error_class = "Starting one task or one future per item with `join_all` or a loop of `spawn`, so that the length of the input decides how many connections, files and buffers are open at once"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[R:a-fan-out-has-a-limit] + type:held::tasks::Tasks", uncovered = "whether the limit suits the system that is called, and `for_each_concurrent(None, ..)`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. With tokio 1.55, 200 tasks behind a `Semaphore` of 8 never had more than 8 in progress; without one nothing holds the number down."
+++

A task is cheap, and what it holds is not. Ten thousand tasks are fine. Ten thousand connections are an
outage, and it happens at the other end.

```rust
let results: Vec<_> = futures::stream::iter(ids)
    .map(|id| fetch(&client, id))
    .buffer_unordered(MAX_AT_ONCE)
    .collect()
    .await;
```

* **Use `buffer_unordered(n)`** for a list, and `buffered(n)` where the results must keep their order.
* **Use a `Semaphore` where the work begins in many places**: `acquire_owned().await`, and move the
  permit into the task, so that it is given back however the task ends.
* **Take the permit before the spawn** where the tasks themselves would use too much memory. Taken
  inside, it limits the work and not the number of waiting tasks.
* **Set the number from what is being protected**, such as the size of a connection pool or a quota,
  and name it. It is a decision, not a detail.
* **Decide what one failure does.** `try_join_all` and `try_buffer_unordered` drop the rest, which
  stops them half way (`[R:a-dropped-future-stops-at-its-await]`).
* **An `await` in a `for` loop is a limit of one.** If that is meant, it is the simplest form.

Failure-mode check, for each fan-out: **with a list a thousand times longer, what runs out first?**
