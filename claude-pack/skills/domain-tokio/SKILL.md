---
name: domain-tokio
description: "Engineering discipline for working in tokio. Covers: a dropped future stops at its await; a fan out has a limit; a lagging receiver is not a closed one; a lock is hidden behind sync methods; a poll keeps the latest waker; a spawned task has an owner; a spawned task loses its context; a timer in a select loop starts again; a tokio file is flushed before it is dropped; an interval catches up in a burst; async tests run on paused time; blocking work cannot be cancelled; every outside wait has a deadline; shutdown waits for what was started"
---

# domain: tokio rules

## A future can be dropped at any await, so whatever must finish together never spans one [R:a-dropped-future-stops-at-its-await]

> Partly held by pack-test:held::testing::cancel_everywhere + pack-detector:ast-grep[cancel-unsafe-in-select] where the controls pack is installed; a cancelled future that no such test covers is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits neon 517a3d0d; helix 385a6b5a; jsonrpsee 5c65daf; qdrant 4fce0037f; sqlx f38c739f; moka 3cb2529 -- read 2026-12-23, for what was added that day.

Cancelling in async Rust is dropping. `select!` drops the branches that lost, `timeout` drops what was
too slow, and `abort` drops the task. The code stops at the `.await` it was waiting in: nothing after
it runs, and only destructors do.

```rust
tokio::select! {
    read = stream.read_exact(&mut header) => read?,   // loses: the bytes so far are gone
    () = stop.cancelled() => return Ok(()),
};
```

* **Look up "Cancel safety"** in the documentation of each call used as a `select!` branch.
  `mpsc::Receiver::recv` and `read` are safe. `read_exact`, `read_to_end`, `write_all` and a lock's
  place in the queue are not.
* **Keep the state outside the future.** A framed reader (`tokio_util::codec`) owns its buffer, so a
  dropped `next()` loses nothing. A future that must go on is pinned outside the loop and polled as
  `&mut future`.
* **`send(value)` that is cancelled drops the value.** Take the place first with `reserve().await`,
  then send, which cannot wait.
* **Give a change that must finish its own task**, and wait on its handle. Dropping the handle does
  not stop the task, so the waiter may be cancelled and the work is not.
* **Clean up in `Drop`, not on the last line.** `Drop` cannot wait, so it hands over anything slow.
* **Record what must be undone before the `.await` that does it.** If `Drop` undoes only what a
  counter or a flag says was done, and the code sets that flag after the reply, a future dropped in
  between undoes nothing.
* **If one task works for a group, its end must not strand the group.** In neon the first caller took the whole
  batch and was then cancelled, and the others waited for an answer that nobody was making. Give the batch
  to a task of its own, or let `Drop` put the rest back.
* **Test every stopping point**: poll a fresh future once, twice, three times and so on, drop it each time,
  and check the state.
* **A database transaction rolls back when dropped, if the driver recorded that it began.** sqlx for
  PostgreSQL raised its depth after the reply to `BEGIN`. A future dropped while it waited put a
  connection with an open transaction back in the pool (f1e94ec3, fixed in 0.9.1). Calls to other
  systems do not roll back at all.

Failure-mode check, for each `.await` inside a future that can be dropped: **if this is the last line
that ever runs, what is left half done?**

## Work started for each item of a list has a limit on how many run at once [R:a-fan-out-has-a-limit]

> Partly held by lint:clippy::disallowed_methods[R:a-fan-out-has-a-limit] + type:held::tasks::Tasks where the controls pack is installed; whether the limit suits the system that is called, and `for_each_concurrent(None, ..)` is held by this instruction alone, and without the pack so is the whole rule.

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

## Choose a channel by what happens when the reader falls behind, and handle each way that a receive ends [R:a-lagging-receiver-is-not-a-closed-one]

> Partly held by lint:clippy::disallowed_methods[R:a-lagging-receiver-is-not-a-closed-one] + type:held::events::Events where the controls pack is installed; what the program does about the missed events is held by this instruction alone, and without the pack so is the whole rule.

```rust
loop {
    match events.recv().await {
        Ok(event) => apply(event),
        Err(RecvError::Lagged(missed)) => { warn(missed); reload().await?; }
        Err(RecvError::Closed) => break,
    }
}
```

`while let Ok(..)` treats both errors as the end. The first burst that outruns the reader then stops
it, with no message, and the service goes on without it.

| Channel | A reader that is too slow means |
|---|---|
| `mpsc`, bounded | the sender waits, so the delay reaches whoever produces |
| `broadcast` | the oldest messages are lost, and the reader is told how many |
| `watch` | only the newest value is seen, and the rest never existed for this reader |
| `oneshot` | does not apply: one value, or the sender was dropped |

* **State and events are different.** "The current configuration" is a `watch`. "An order arrived" is
  an `mpsc`. An event sent through a `watch` is lost, and state sent through an `mpsc` arrives stale.
* **After `Lagged`, reload the whole state**, since the changes that would have led to it are gone.
* **Handle a failed `send`.** It means that no receiver exists any more, which is often the only sign
  that a worker died.
* **Bound it, and choose what a full channel does**
  (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`): wait, refuse with `try_send`, or drop
  and count.

Failure-mode check, for each `recv` loop: **which of its exits means that everything is finished, and
which means that something went wrong?**

## Put a lock inside a type whose methods are not async, so that no guard can cross an await [R:a-lock-is-hidden-behind-sync-methods]

> Partly held by lint:clippy::disallowed_types[R:a-lock-is-hidden-behind-sync-methods] + type:held::locked::Locked + lint:clippy::await_holding_lock where the controls pack is installed; a call back into the same locked value from inside its own closure is held by this instruction alone, and without the pack so is the whole rule.

Whether a guard crosses an `.await` is a property of every place that locks. Hide the lock, and it
becomes a property of one small type.

```rust
#[derive(Clone, Default)]
pub struct Sessions(Arc<std::sync::Mutex<Vec<Session>>>);

impl Sessions {
    pub fn add(&self, session: Session) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).push(session);
    }
}
```

No method is `async` and none returns a guard, so a caller has nothing to hold across a wait.

* **Use the standard mutex for data in memory.** It is held for a few instructions, and that is not
  blocking in any sense that matters.
* **Use `tokio::sync::Mutex` only where the wait is the point**, as with one connection used in
  turns. A task that owns the connection and takes commands by channel is often simpler, and it can
  be asked to stop.
* **Never hold either across a call to another service.** Everyone who needs the lock then waits for
  that service.
* **Read, release, wait, then lock again and check**: after the wait the data may have changed.
* **Do not call back into your own type, or run a caller's closure that can, with the lock held.**
  Neither mutex can be locked twice by one owner.
* **Wake a waker, and drop a value you were given, after the guard is gone.** Both run someone else's
  code, which may want the same lock. Move them out under the lock, release it, then wake or drop.
  tokio fixed this deadlock in five of its own types in 2026 (11d1ca09, 3536cd69, 55fbab70, 6303e188,
  babd90de).
* **Take the value out with `let` before you match on it.** In `if let Some(h) = m.lock().unwrap().remove(&id)`
  the guard lives until the end of the body, and also in `match` and `while let`. Edition 2024 frees it only for
  the `else` (run on Rust 1.96, both editions). A `let` line or a plain `if` frees it at once. tauri called a
  handler in such a body, and the next command waited for ever (66f873d).
* **In a `Drop`, never `unwrap` a lock.** After a panic elsewhere it is poisoned, and a second panic
  while unwinding ends the process. Use `PoisonError::into_inner`, or return.
* **Keep `clippy::await_holding_lock` on** for the code that still locks directly. It is on by default, and
  does not report a `tokio::sync` guard.

Failure-mode check, for each lock: **can a caller of this type hold the guard while it waits?**

## A hand-written poll stores the waker of its latest call, and takes it back when the future is dropped [R:a-poll-keeps-the-latest-waker]

> Partly held by lint:clippy::disallowed_methods[std::task::Context::waker] + pack-test:held::testing::wakes_the_last_waker where the controls pack is installed; a `Poll::Pending` returned with no waker stored is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits quinn 933efede, cdd79406, 8fe66c31; hyper 743a3ba0; sqlx c0ec9c0b, ea37ec4a; tokio 471d65de -- read 2026-12-23; extended from commits h2 4549c4f, 30998f2; wasmtime b6eef2233; polars ab2624867, read 2026-12-23.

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

## Every spawned task has an owner that waits for it, and its result is read [R:a-spawned-task-has-an-owner]

> Partly held by lint:clippy::disallowed_methods[R:a-spawned-task-has-an-owner] + type:held::tasks::Tasks where the controls pack is installed; what the program does when a task ends is held by this instruction alone, and without the pack so is the whole rule.

Dropping a `JoinHandle` does not stop the task. It detaches it: the task runs on, and its panic or its
`Err` goes to nobody. A consumer loop that died this way looks exactly like one with nothing to do.

```rust
tokio::spawn(consume(queue));                  // detached: who learns that it ended?

let mut tasks = tokio::task::JoinSet::new();   // owned: dropping the set aborts what is left
tasks.spawn(consume(queue));
while let Some(ended) = tasks.join_next().await {
    ended??;                                   // a panic, then the task's own error
}
```

* **Keep tasks in a `JoinSet`**, a field of the type that started them, so that their life cannot be
  longer than their owner's. For tasks that end on their own by the thousand, a `TaskTracker` from
  `tokio-util` counts them without keeping each result.
* **Read both layers of the result.** The outer `Err` is a panic or an abort, the inner one is yours.
* **Decide what a dead task means.** For a loop that should never end, any return is a failure: stop
  the process, or restart the loop with a delay and a count.
* **Make detaching a named act.** Where nobody needs the outcome, call one function, such as
  `detach(name, future)`, that logs an error or a panic. A bare `tokio::spawn(..);` is then always a
  mistake that a search finds.

Failure-mode check, for each `spawn`: **if this task panics now, which line finds out?**

## A spawned task inherits neither the tracing span nor the task-locals, so pass them on [R:a-spawned-task-loses-its-context]

> Partly held by lint:clippy::await_holding_invalid_type[tracing::span::Entered,tracing::span::EnteredSpan] + type:held::tasks::Tasks::spawn where the controls pack is installed; a thread or blocking closure, which starts with no span is held by this instruction alone, and without the pack so is the whole rule.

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

## A future written inside a select loop starts again on every turn, so pin what must last outside it [R:a-timer-in-a-select-loop-starts-again]

> Partly held by pack-test:total-time-under-steady-traffic where the controls pack is installed; a select loop without a test of its total time is held by this instruction alone, and without the pack so is the whole rule.

```rust
let limit = tokio::time::sleep(SESSION_LIMIT);
tokio::pin!(limit);
loop {
    tokio::select! {
        message = inbox.recv() => match message { Some(m) => handle(m).await?, None => break },
        () = &mut limit => return Err(SessionError::TooLong),
    }
}
```

`select!` evaluates each branch's expression every time it is reached. A timer inside therefore
measures the time since the last event, and a timer outside measures the time since the start.

* **Both are useful, so say which one it is**: `IDLE_LIMIT` inside, `SESSION_LIMIT` outside. To restart
  a pinned timer on purpose, call `limit.as_mut().reset(deadline)`.
* **The same holds for any future with progress in it.** A request started inside the loop is dropped
  and sent again on each turn. Start it once, outside.
* **A finished future must not be polled again.** Leave the loop, or guard the branch with
  `, if !done`.
* **Branches are tried in random order.** Add `biased;` where one must win, such as shutdown, and put
  it first.
* **While a handler runs, no branch is watched.** `handle(m).await` above delays the limit and
  shutdown for as long as it takes, so a slow handler goes to a task.

Failure-mode check, for each branch of a `select!` in a loop: **should this start again whenever
another branch fires?**

## Flush a tokio file or an async writer before you drop it, and read the result [R:a-tokio-file-is-flushed-before-it-is-dropped]

> Partly held by type:held::files::flushed + lint:clippy::disallowed_methods[R:a-tokio-file-is-flushed-before-it-is-dropped] where the controls pack is installed; a file made by File::open or from std, a socket, and the writer of another crate is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits databend 908f0b42; Rocket 67ad831; datafusion d0d93117; cloud-hypervisor 562af12 -- read 2026-12-23.

tokio writes to a file on another thread. `write_all` returns when the last part has been handed over, not
when it has been written.

```rust
let mut f = tokio::fs::File::create(&path).await?;
f.write_all(&data).await?;
f.flush().await?;                 // waits for the last write, and returns its error
```

| tokio 1.55, Windows | without `flush` | with `flush` |
|---|---|---|
| 20 MB, length read at once after the drop | too short in 3 of 100 | 0 of 100 |
| file opened only for reading | `write_all` is `Ok` | `PermissionDenied` |

With files of 100 kB no run was short in 200, so a small test does not show it. The lost error shows every time.

* **Call `flush().await?` after the last write**, on every path that counts as success.
* **For one whole buffer, use `tokio::fs::write`.** It does the write and returns the error. Rocket's repair was
  this.
* **A `tokio::io::BufWriter` that is dropped writes nothing of what it holds.** Three bytes gave a file with 0
  bytes. A destructor cannot wait.
* **`std::io::BufWriter` does write in its `Drop`, and throws the error away.** Call `flush()?` or
  `into_inner()?`.
* **For a pipe or a socket, use `shutdown().await`** when the other side waits for the end.
* **A flush is not a sync.** Data that must survive a power cut also needs `sync_all`
  (`[R:a-file-is-on-disk-before-its-name-points-to-it]`).
* **Test with a full disk or a read-only file**, and assert that the function returns an error.

Failure-mode check, for each writer: **which line would report that the last byte could not be written?**

## An interval makes up missed ticks at once, so choose its missed-tick behaviour [R:an-interval-catches-up-in-a-burst]

> Partly held by lint:clippy::disallowed_methods[tokio::time::interval,tokio::time::interval_at] where the controls pack is installed; many instances that all call on the same second, and a `sleep` used as an interval is held by this instruction alone, and without the pack so is the whole rule.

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

## A test of timeouts and retries pauses the clock, and never sleeps for real [R:async-tests-run-on-paused-time]

> Partly held by pack-detector:ast-grep[real-sleep-in-a-test] where the controls pack is installed; a real sleep in a test helper, and a race that one thread cannot show is held by this instruction alone, and without the pack so is the whole rule.

```rust
#[tokio::test(start_paused = true)]
async fn gives_up_after_the_limit() {
    let started = tokio::time::Instant::now();
    let answer = lookup(&Silent).await;
    assert!(matches!(answer, Err(LookupError::TooSlow { .. })));
    assert_eq!(started.elapsed(), LOOKUP_LIMIT);
}
```

With the clock paused, time stands still while any task can run, and jumps to the next timer when all
are waiting. The test is exact and takes no time. It needs tokio's `test-util` feature, for tests only.

* **Use `tokio::time::Instant`** in the code under test. `std::time::Instant` is not paused.
* **Never wait for "long enough".** Wait for the event itself: a `oneshot`, a `Notify`, a joined
  handle. A `sleep` in a test is a guess about someone else's machine.
* **Do not pause the clock around real I/O.** While a socket is waited for, the runtime looks idle,
  so time jumps and the timeout fires. Use `tokio::io::duplex` or `tokio_test::io::Builder` instead.
* **`#[tokio::test]` runs on one thread.** Races between threads do not appear there. Use
  `flavor = "multi_thread"` for them, and `loom` for code that has its own atomics.
* **Test the cancelled path as well**: poll the future once, drop it, and check what is left
  (`[R:a-dropped-future-stops-at-its-await]`).

Failure-mode check, for each test with a duration in it: **would it still pass on a machine ten times
slower?**

## A timeout or an abort acts only at an await, so blocking work needs its own way to stop [R:blocking-work-cannot-be-cancelled]

> Partly held by lint:clippy::disallowed_methods[R:blocking-work-cannot-be-cancelled] + type:held::blocking::Blocking::run where the controls pack is installed; a closure that never looks at its stop signal is held by this instruction alone, and without the pack so is the whole rule.

The runtime regains control only when a future returns `Pending`. Until then it cannot check a timer,
switch task or stop this one.

* **`timeout` over code with no `.await` never fires.** It even reports success, late.
* **`spawn_blocking` moves the wait and does not make it stoppable.** Once the closure has started,
  `abort` has no effect, and a `timeout` around the handle abandons the closure without ending it. It
  keeps its thread, and the runtime waits for it at shutdown unless `shutdown_timeout` is used.
* **Give the closure a way to stop**: a `CancellationToken` or an `AtomicBool` that it checks in its
  loop, and a time limit of the blocking call's own, such as a socket or a busy timeout.
* **Limit how many run.** The blocking pool allows 512 threads, which suits waiting and not
  computing. Put a `Semaphore` of about the number of cores before computation, or use a pool made
  for it, such as `rayon`, and send the result back on a `oneshot`.
* **`join!` does not make computation parallel.** Its branches share one task: two busy branches of
  50 ms took 100. Only separate tasks can run on separate threads.
* **Split a long loop** with `tokio::task::yield_now().await` every few hundred microseconds, if it
  must stay in async code.

What may block at all inside async code is `[R:async-all-the-way]`.

Failure-mode check, for each computation and `spawn_blocking`: **what makes this stop early, and how
long after it is asked to?**

## Every wait on something outside the process has a deadline, set where the request begins [R:every-outside-wait-has-a-deadline]

> Partly held by lint:clippy::disallowed_methods[R:every-outside-wait-has-a-deadline] + type:held::wait::Timed where the controls pack is installed; limits that add up, and a client library that the ban does not list is held by this instruction alone, and without the pack so is the whole rule.

Tokio adds no deadline of its own. A peer that disappears without closing the connection leaves a read
waiting until something else ends it, and nothing else may exist.

```rust
let answer = tokio::time::timeout(LOOKUP_LIMIT, client.lookup(id))
    .await
    .map_err(|_| LookupError::TooSlow { limit: LOOKUP_LIMIT })??;
```

* **Put the limit in the client's constructor**, so that every call has one, and a caller that needs
  another says so. Check what the client's own default is: for many it is none.
* **Pass a deadline, not a duration, through nested calls.** Three calls with ten seconds each are
  thirty. Take an `Instant` where the request begins, and use `timeout_at`.
* **Make the wait for a permit, a pooled connection or a lock part of the limit.** Under load that is
  where the time goes.
* **A timeout is an answer of its own**: a variant that carries the limit
  (`[R:errors-name-what-failed]`). It does not say that the other side did nothing, so a change that
  timed out is asked about or repeated safely, never assumed to have failed.
* **Retry with a growing, random delay and a limit on attempts**, and only what is safe to repeat.
* **A timeout works only at an `.await`** (`[R:blocking-work-cannot-be-cancelled]`).

Failure-mode check, for each call that leaves the process: **if no answer ever comes, which line gives
up, and after how long?**

## Shutdown is a request that every task hears and a wait for them to finish, with a limit [R:shutdown-waits-for-what-was-started]

> Partly held by lint:clippy::disallowed_methods[tokio::signal::ctrl_c] + pack-test:held::tasks::Tasks::finish where the controls pack is installed; a return from `main` that skips the wait is held by this instruction alone, and without the pack so is the whole rule.

When the runtime is dropped, every task is dropped at its next `.await`. The buffer is not flushed and
the message is not acknowledged. The process still exits with 0.

```rust
let stop = CancellationToken::new();
let work = TaskTracker::new();
work.spawn(consume_until(queue, stop.child_token()));

stop_requested().await;              // SIGTERM or Ctrl-C
stop.cancel();
work.close();
if tokio::time::timeout(GRACE, work.wait()).await.is_err() {
    tracing::error!(left = work.len(), "stopped before all work had finished");
}
```

* **Three steps, in this order**: stop accepting, tell everyone, wait. The wait has a limit shorter
  than the one of whoever sends the kill (10 seconds for Docker, 30 for Kubernetes, 90 for systemd,
  unless set).
* **Each loop has a branch for `stop.cancelled()`** where it is safe to stop: between two messages
  and not within one.
* **Listen for SIGTERM on Unix** as well as Ctrl-C. A service manager sends the first.
* **Give each task a child token**, as above, so that a part can be stopped alone, and stopping the whole stops
  the parts.
* **Make the wait visible.** Log what was still running at the limit.
* **Still survive `kill -9`.** A graceful stop saves time. It is not what makes data safe.

An HTTP server's half of this is `[R:a-server-finishes-what-it-accepted]`.

Failure-mode check: **if SIGTERM arrives while this line runs, what is lost?**

<!-- relearn:generated v0.9.0 sha256=3651728926265ef02082fb09fd20ecd8a8d29b52a425fc9dee956772808d9d7e rules=R:a-dropped-future-stops-at-its-await,R:a-fan-out-has-a-limit,R:a-lagging-receiver-is-not-a-closed-one,R:a-lock-is-hidden-behind-sync-methods,R:a-poll-keeps-the-latest-waker,R:a-spawned-task-has-an-owner,R:a-spawned-task-loses-its-context,R:a-timer-in-a-select-loop-starts-again,R:a-tokio-file-is-flushed-before-it-is-dropped,R:an-interval-catches-up-in-a-burst,R:async-tests-run-on-paused-time,R:blocking-work-cannot-be-cancelled,R:every-outside-wait-has-a-deadline,R:shutdown-waits-for-what-was-started -- DO NOT EDIT; regenerate with `relearn build` -->
