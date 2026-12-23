+++
tag = "R:state-read-before-an-await-is-stale-after-it"
title = "What was read before an await may have changed after it, so read again, or make the change in one step"
error_class = "Reading shared state, awaiting, and then writing a value computed from the old reading, on the belief that one thread means no races, so that two overlapping calls lose an update, or a slow early response overwrites a later one"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/shared-state-in-async + lint:require-atomic-updates + type:TS2322", uncovered = "a decision made before the await, a field written after it, and two processes", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, two overlapping payments of 30 and 50 from a balance of 100 left 50 and not 20."
+++

One thread means that no other code runs *between* awaits. At each `await`, any other handler may run
to its own next one.

```js
async function pay(n) {
  const b = balance;        // both calls read 100
  await audit(n);
  balance = b - n;          // the last to finish wins: 50, not 20
}
```

* **Read, decide and write with no `await` between them.** `balance -= n` after the `await` is right.
  `balance = balance - await cost()` is not: the left operand is read before the wait. Nor is
  `balance -= await cost()`, for the same reason. ESLint's `require-atomic-updates` reports both.
* **Only the latest request may update the screen.** A search box that sends one request for each key
  shows whichever answer comes last. Abort the previous request, or compare a sequence number before
  using the answer.
* **Store the promise, not the result, when filling a cache.** Between the miss and the answer, every
  other caller also misses.

```js
let config;
const getConfig = () => (config ??= load().catch((e) => { config = undefined; throw e; }));
```

* **Put a lock where a sequence must not overlap**, a small promise queue for example. Keep it narrow.
* **Memory is not the only state.** Two server processes share a database and not a variable, so the
  check belongs in the write (`[R:a-read-then-write-is-one-transaction]`).

Failure-mode check, for each `await`: **which values read above it are used below it, and who could
have changed them?**
