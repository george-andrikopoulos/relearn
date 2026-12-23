+++
tag = "R:a-delay-is-a-minimum-and-has-a-ceiling"
title = "A timer's delay is a minimum, and one over 24.8 days fires at once"
error_class = "Scheduling far ahead with `setTimeout`, whose delay overflows at 2^31 milliseconds and becomes 1, using `setInterval` for work that can take longer than its interval so that runs overlap, or counting ticks to measure time"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:no-restricted-globals + lint:no-restricted-imports + type:TS2345", uncovered = "time measured by counting ticks", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, `setTimeout(resolve, 2 ** 31)` fired after 3 ms, with a warning."
+++

```js
setTimeout(renew, 30 * 24 * 60 * 60 * 1000);   // 30 days: over the limit, so it fires now
```

The delay is a signed 32-bit number of milliseconds, so the longest is 2,147,483,647, about 24.8 days.
Node prints a warning and uses 1. A monthly renewal then runs in a tight loop.

* **The same limit holds for `AbortSignal.timeout`** and for `setTimeout` from `node:timers/promises`. A
  request with a limit of 30 days is aborted at once.
* **Do not keep a long schedule in memory.** Store the due time, and look every few minutes for what is
  due. That also survives a restart, which a timer does not.
* **A delay is the earliest time, not the time.** The callback waits for whatever is running
  (`[R:a-long-task-blocks-every-other]`), and a browser slows the timers of a hidden tab to once a
  second or less.
* **Repeat async work with a loop, not `setInterval`**, which does not wait for a promise. The next run
  starts while the last is still going.

```js
while (!signal.aborted) { await poll(); await setTimeout(5_000, undefined, { signal }); }
```

Here `setTimeout` comes from `node:timers/promises`, and rejects when the signal aborts.
* **Measure elapsed time with `performance.now()`**, never by counting ticks
  (`[R:a-date-string-says-its-zone]`).
* **Call `unref()`** on a Node timer that should not keep the process alive.

Failure-mode check, for each timer: **can the delay pass 24 days, and what happens if the work outlasts
it?**
