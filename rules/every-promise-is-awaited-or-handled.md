+++
tag = "R:every-promise-is-awaited-or-handled"
title = "Every promise is awaited, returned or explicitly handled, and an async callback is never given to code that ignores it"
error_class = "Calling an async function without `await`, `return` or a `.catch` -- a floating promise -- or passing an async callback to `forEach`, an event emitter or a property expecting a void function, so the work runs unordered after the caller has moved on, its rejection becomes an unhandled rejection that terminates a Node process or vanishes into a browser console, and a `try/catch` around the call catches nothing"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:@typescript-eslint/no-floating-promises + lint:@typescript-eslint/no-misused-promises + lint:@typescript-eslint/return-await", uncovered = "a promise kept in a variable and forgotten, and an async function set as `button.onclick`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. A missing `await` is not a type error unless the type-aware lints are on, and `forEach(async ...)` type-checks perfectly; the failure arrives later, out of order, and in Node as a process exit attributed to no line the reader can find."
+++

A promise nobody awaits is work nobody waits for and a failure nobody hears. Node terminates
the process on an unhandled rejection by default (since version 15); a browser logs it and
carries on. Neither is a decision the code made.

```ts
items.forEach(async (i) => { await save(i); });   // forEach ignores the promises: returns at once
await Promise.all(items.map((i) => save(i)));     // waits for all; the first rejection rejects

try { save(item); } catch { /* never runs: the rejection happens later */ }
```

* **`await` it, `return` it, or end it in a `.catch` that handles the error.** A deliberate
  fire-and-forget is written `void work().catch(report)`, so the decision and the error path
  are both on the page.
* **`forEach` and most event APIs ignore a returned promise.** Use `for … of` with `await` for
  sequential work, `Promise.all` over `map` for concurrent work, and `Promise.allSettled` when
  every outcome is wanted — its results are values to check, not exceptions.
* **A test awaits its assertion.** Since version 5, `fc.assert` of fast-check always returns a promise. A
  test of a false law that did not await it was shown as passed.
* **Bound the concurrency.** `Promise.all` over ten thousand items starts ten thousand requests
  at once; use a limiter (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`).
* **Cancellation is passed, not implied**: an `AbortSignal` threaded through to `fetch` and
  timers, because a promise cannot be cancelled from outside.

The type-aware lints hold this exactly: `@typescript-eslint/no-floating-promises` (a promise
left unhandled in a statement) and `no-misused-promises` (a promise-returning function where a
void callback or a condition is expected). Turn both on, and fail the gate on them.

Failure-mode check, for every call that returns a promise: **who waits for this, and where does
its rejection go?**
