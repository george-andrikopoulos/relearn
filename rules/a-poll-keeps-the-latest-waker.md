+++
tag = "R:a-poll-keeps-the-latest-waker"
title = "A hand-written poll stores the waker of its latest call, and takes it back when the future is dropped"
error_class = "Storing a waker only when none is stored, or returning `Pending` on a path that arranged no wake-up, so that a future which moved to another task is never woken and hangs under a timing that tests rarely produce"
home = { kind = "domain", name = "tokio" }
created = "2026-12-23"
origin = "codified"
source = "Commits quinn 933efede, cdd79406, 8fe66c31; hyper 743a3ba0; sqlx c0ec9c0b, ea37ec4a; tokio 471d65de -- read 2026-12-23; extended from commits h2 4549c4f, 30998f2; wasmtime b6eef2233; polars ab2624867, read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods[std::task::Context::waker] + pack-test:held::testing::wakes_the_last_waker", uncovered = "a `Poll::Pending` returned with no waker stored", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five Rust projects had fixed it. With tokio 1.55, a future polled once and then moved into a spawned task was never woken when it kept its first waker, and was woken when it kept the latest."
+++

A future that returns `Pending` must have arranged for someone to wake it. The waker belongs to the
task that polled last, and a future can move between tasks, so an earlier waker wakes the wrong one.

```rust
fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
    let mut state = self.shared.lock();
    if state.ready { return Poll::Ready(()); }
    match &mut state.waker {
        Some(waker) => waker.clone_from(cx.waker()),       // not: if waker.is_none()
        None => state.waker = Some(cx.waker().clone()),
    }
    Poll::Pending
}
```

* **Do not write a `poll` if an `async` block with `Notify`, a channel or `poll_fn` will do.** They
  keep the waker for you.
* **Replace the waker on every `Pending`.** `clone_from` skips the work when it is the same one.
* **Check the condition and store the waker under one lock.** Between a check and a later store, the
  event can happen and wake nobody.
* **The same holds for `Notify`.** Create `notified()` first, then check the condition, then wait.
  `notify_waiters` wakes only the futures that exist already. In wasmtime a
  reader of stdin waited for ever until both were put under one lock (b6eef2233).
* **Where several sides wait, wake each of them.** h2 had three wakers for one stream, and a reset woke two
  (30998f2).
* **For each `Pending`, name what will wake it.** Return it only if an inner `poll` in this call
  returned `Pending`, or if you stored the waker. If you stop early with work left, call
  `cx.waker().wake_by_ref()` first.
* **Wait only for what this call needs.** A flush that also waited to read hung for good in sqlx when
  the peer had nothing more to say.
* **Remove the registration in `Drop`**, and when the work ends. Otherwise a map of waiting tasks
  grows with every cancelled one.
* **Test it by moving it**: poll once, move the future into `tokio::spawn`, then cause the event.

Failure-mode check, for each `Poll::Pending` you return: **which line makes sure that this task, and
not the one before, is woken?**

Waking happens after the lock is released: `[R:a-lock-is-hidden-behind-sync-methods]`.
