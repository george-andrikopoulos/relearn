---
name: domain-shared-state
description: "Engineering discipline for working in shared-state. Covers: a check before the lock is made again inside; a file is on disk before its name points to it; a state is recorded before it is announced; a worker that stops tells its waiters; an argument is read not edited; only your own code runs under a lock"
---

# domain: shared-state rules

## Repeat a check after you get the lock, and compare the thing itself, not only its name [R:a-check-before-the-lock-is-made-again-inside]

> Written down from Commits nvm 739a1f2; zfs a2dee0d84; h2 be12983; kafka 23d53d245f; caddy 99687582; trpc 65cfaadc -- in shell, C, Rust, Java, Go and TypeScript -- read 2026-12-23.

Waiting for a lock is time in which others work. What was true before the wait is a guess after it.

```text
if installed(v): return
lock
if installed(v): unlock, return      the one we waited for may have done it
install(v)
```

* **Check again as the first act inside the lock.** The check outside is only a shortcut, and it may be
  removed without harm.
* **Compare identity, not only the key.** A client left, came back under the same name, and Kafka then
  removed its new session. Keep the object, a generation number or a connection id, and remove only if
  it still matches.
* **Read sizes and limits under the lock that protects them.** ZFS read the file size first, waited, and
  wrote past the new end.
* **After any wait, ask whether you are still wanted.** trpc fetched new parameters for a subscription
  that had been cancelled, and opened a connection that nothing closed.
* **Where the state is outside the process**, put the check into the write: a condition in the `UPDATE`,
  `mkdir` for a lock folder, an "if unchanged" header.

Failure-mode check, for each decision: **could someone have changed this between the line that read it and
the line that uses it?**

`[R:state-read-before-an-await-is-stale-after-it]` (JavaScript) and `[R:a-read-then-write-is-one-transaction]`
(SQL) are the same mistake where there is no lock.

## Sync a file before you rename it, and sync its directory before you rely on the new name [R:a-file-is-on-disk-before-its-name-points-to-it]

> Written down from Commits etcd cf31e1f60, 780ec6178; pebble 79b311b8, 15b500fb, d9a912e8; prometheus 5ea6bdca1, e46ec89de; neon f3e4f85e, cde1654d; tantivy c3cc9340; raft-engine 29a4e7c -- read 2026-12-23.

A rename is atomic for a program that reads the folder. It says nothing about what is on the disk
after a power cut. Syncing a file does not sync the folder entry that names it.

```text
write  data.tmp
sync   data.tmp                 the content is on the disk
rename data.tmp -> data
sync   the folder               the name is on the disk
write and sync the marker       only now may anything say "use data"
```

* **Sync the file before the rename**, and stop if the sync fails. A failed sync can drop the data, so
  a second try that succeeds proves nothing. neon ends the process instead.
* **Sync the folder after the rename**, not the file again. neon had synced the wrong one.
  Windows refuses the call: Go says `Access is denied`. Skip it there, and only there.
* **Sync before you write whatever refers to it**: a marker, a manifest, a log record. Pebble created
  a file and its marker, then synced the folder once, and a crash could keep only the marker.
* **Do the same when the file already exists.** A retry that finds it does not know that the earlier
  attempt reached its last sync.
* **Use a library that names this**, and read what its `sync` or `flush` does. A flush often reaches
  only the operating system. One engine's own `sync()` did not sync the active log.
* **Skip it on purpose for what can be made again**: a cache, a build output. Each sync costs
  milliseconds. Say so in a comment.

Failure-mode check: **if the power went now, which names on the disk would point to something that is
not there?**

The shell form, for readers and not for power cuts, is `[R:a-redirect-empties-its-target-first]`.
`[R:a-state-is-recorded-before-it-is-announced]` is the same order in memory.

## Finish the record before the step that lets anyone else act on it [R:a-state-is-recorded-before-it-is-announced]

> Written down from Commits sqlx 5d3787ef; vector 655e4a936; grpc-go e4711283; celery 0a21142a; zfs acd414732; guava ebffd0d52 -- read 2026-12-23.

The other side can run between any two of your lines. Once it can see the item, it may use it, finish
with it and update the same state, all before your next line.

```text
wrong:  push the connection to the pool    another task takes it: count 0 - 1 wraps around
        count += 1

right:  count += 1                         for a moment the count is one too high: harmless
        push the connection to the pool
```

* **Put the announcing step last**: the send, the wake, the cancel, the push, the close, the rename.
* **Pick the order whose half-way state is harmless.** One too many makes a reader look and find
  nothing. One too few makes it wrap, or skip real work.
* **Set the final state before you cancel.** In grpc-go, whoever woke from the cancellation could
  still see a running stream.
* **Build it completely before you publish it.** Celery made a session visible before its statements were
  prepared, and ZFS a list before its first entry was in it. Use a local variable, and assign last.
* **On the way out, reverse it**: take the item back first, then lower the count.
* **Or do both steps under one lock**, so that nobody can see the middle.
* **Test it by putting a pause between the two lines.** If the pause breaks the program, the order is
  wrong.

Failure-mode check, for each send, wake or cancel: **if the other side ran to its end before my next
line, what would it find wrong?**

`[R:transient-state-is-not-a-terminal-state]` is the reader's half, for a queue without locks.
`[R:a-dropped-future-stops-at-its-await]` needs the same order for a different reason.

## Every way out of a worker answers those who wait for it [R:a-worker-that-stops-tells-its-waiters]

> Written down from Commits neon 72b3c9cd, 517a3d0d; consul 0ac8ae6c3; moby f138a5bba9; h2 30998f2; celery 992e9b5d; netty 1cc6a79d4, 3e8052465; undici 9ceae23f; trpc 89c7140c -- in Rust, Go, Python, Java and JavaScript -- read 2026-12-23.

The normal path answers. The hang is on another path: an early return, a shutdown, a cancel, an error
inside the code that reports errors. Nothing crashes and nothing is logged.

```text
wrong:  loop { job = take(); if shutting_down { return }; job.reply(run(job)) }
right:  loop { job = take(); if shutting_down { job.reply(Stopped); break }; ... }
        for each job still in the queue: job.reply(Stopped)
```

* **List the exits, and name for each the line that answers.** Include a panic or exception, a cancel,
  a full queue, and an answer that could not be decoded.
* **Put the answer in what always runs**: `finally`, `defer`, a guard's `Drop`. Then a new early return
  cannot skip it.
* **Answer those who are still in the queue** when the worker ends, and refuse those who come later.
* **Tell every kind of waiter.** h2 woke the receiving task after a reset, and not the sending one.
* **Give the answer that is final.** Celery stored "will retry" for a task that nothing would run again,
  so callers waited.
* **Check the error path's own errors.** Netty passed an empty cause to its "failed" call. That threw,
  and the handshake never ended.
* **Give the waiter a limit as well.** It is the second line of defence, and it is what makes the
  missing answer visible.

Failure-mode check, for each `return` in this worker: **who is waiting now, and which line tells them?**

The waiter's half is `[R:every-outside-wait-has-a-deadline]` in tokio and
`[R:every-goroutine-has-a-way-to-stop]` in Go.

## Copy an object you were given before you change it, down to the part you change [R:an-argument-is-read-not-edited]

> Written down from Commits moby 9ebbf652bd; go 350118666d; go-redis 46ddf76; quic-go 5626d56b; fastify 5c081d4b; deno 3c5584106; vite b4bf59686; typeorm b8dbca51; socket.io a3961e05; urllib3 8afb98b; polars 3f58c8fc9; celery 028df35e -- read 2026-12-23.

The first call works. The second one, with the same options object, gets what the first one left in it.

```js
header(name, value) { this.h[name] = value }            // keeps the caller's array
// later: this.h['set-cookie'].push(cookie)             // and grows it, on every request

header(name, value) { this.h[name] = Array.isArray(value) ? [...value] : value }
```

Three requests that shared one default array of one cookie left four cookies in it.

* **Put a default in a local variable**, not back into the options you were given.
* **Copy what you will change, and the level you change it at.** `{...opts}`, `dict.copy()`, `*cfg` in Go
  and `tls.Config.Clone()` are one level deep: the slice or the header map inside is still the caller's.
  Go's own `net/http` had that bug.
* **Copy what you keep.** If you read the object again later, on a reply or a retry, the caller may have
  changed it in between.
* **Sharing is normal**: a module-level default, one client for ten workers. A write then is a data race.
* **Where a function must change its argument, say so in the name**, and return nothing.
* **In Rust, take `&T` or an owned `T`** and the compiler holds this. An `Arc<Mutex<T>>` gives it away.
* **Test it**: call twice with one frozen or deeply compared object. `Object.freeze` is one level deep too.

Failure-mode check: **if the caller passes this same object again, or from two threads, what is different
the second time?**

Python's shared default value is `[R:a-default-argument-is-evaluated-once]`. How deep a copy goes is
`[R:a-copy-is-one-level-deep]`. The same from the owner's side, in Java, is
`[R:no-reference-to-internals-escapes]`.

## Under a lock, run only code that you can see to its end [R:only-your-own-code-runs-under-a-lock]

> Written down from Commits h2 ab6f148; celery 30838641, 30402bd0; minio 22aa16ab, 3415c4dd; consul 1b3b4fc65; kafka 1808171138; spring-framework 66cce0bb3b, 50a26dbe97 -- in Rust, Python, Go and Java -- read 2026-12-23.

A lock is safe to hold while you can name every line that runs until it is released. A call that leaves
your code can come back for the same lock, or wait for someone who needs it.

```text
wrong:  lock; for each listener: listener(event); unlock
right:  lock; to_call = copy of listeners; unlock; for each: listener(event)
```

* **Take what you need, unlock, then call.** This holds for listeners, factories, loaders, and
  "compute if absent" functions of a concurrent map.
* **Do not send or receive under a lock.** A queue is only free until it is full. In minio the sender
  held the lock that the closing side needed.
* **A destructor or finaliser is a call.** Dropping a user's value ran code that wanted h2's lock.
  Python's garbage collector can run `__del__` at any allocation, also inside your own locked section.
* **Give locks one order, and write it down.** Kafka's repair was one sentence: the store lock first,
  then the position lock. Two orders in two places deadlock only when both run together.
* **After you lock again, check again**: `[R:a-check-before-the-lock-is-made-again-inside]`.
* **Test it** with a callback that calls back, and with a queue of size one.

Failure-mode check, for each call between lock and unlock: **can I open its source and see that it takes
no lock and waits for nothing?**

Local forms: `[R:shared-state-is-locked-or-owned]` (Go), `[R:a-lock-is-hidden-behind-sync-methods]`
(tokio), `[R:never-block-on-a-rust-lock-while-attached]` (pyo3).

<!-- relearn:generated v0.1.0 sha256=e467baf1ed924f4a948332eb60b8e850a9470491dc94539311dcbcd693654fa6 rules=R:a-check-before-the-lock-is-made-again-inside,R:a-file-is-on-disk-before-its-name-points-to-it,R:a-state-is-recorded-before-it-is-announced,R:a-worker-that-stops-tells-its-waiters,R:an-argument-is-read-not-edited,R:only-your-own-code-runs-under-a-lock -- DO NOT EDIT; regenerate with `relearn build` -->
