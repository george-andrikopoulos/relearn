+++
tag = "R:a-caught-value-is-unknown"
title = "A caught value is unknown: narrow it, chain the cause, and throw Errors that name what failed"
error_class = "Writing `catch (e: any)` or reading `e.message` from a caught value as if it were always an Error, when JavaScript can throw anything -- a string, a plain object, undefined -- so the handler itself throws; rethrowing a new error without `cause`, so the original stack is lost; or throwing strings and generic Errors whose message is the only description of what failed, so callers branch by parsing text"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/cause-kept + lint:@typescript-eslint/only-throw-error + compiler:TS18046", uncovered = "a cause lost in a helper that throws for you, and catching more than you can handle", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. The checker has said the truth about caught values since `useUnknownInCatchVariables` joined `strict`, and `catch (e: any)` is the one-word way to stop it saying so; the handler written that way is the code that runs when something has already gone wrong, so its own failure hides the first."
+++

`throw` accepts any value, so a `catch` binding has no type the checker can promise. With
`useUnknownInCatchVariables` (part of `strict` since 4.4) it is `unknown`, which is the truth;
`catch (e: any)` puts the lie back.

```ts
try {
  await charge(order);
} catch (err) {
  if (err instanceof CardDeclined) return retryLater(order);
  throw new OrderFailed(order.id, { cause: err });   // keeps the original and its stack
}
```

* **Narrow before reading.** `instanceof` for your own classes, `err instanceof Error` before
  `.message`; anything else is reported as the unknown value it is (`String(err)`), not
  dereferenced.
* **Chain with `cause`** (ES2022): `new Error(message, { cause })`. Node and browser consoles
  print the chain; without it the original stack is gone and the log shows only the wrapper.
* **Throw `Error` subclasses that name the failure**, with the values as properties and `name`
  set, so a handler branches on the class and reads fields rather than matching a message
  (`[R:exceptions-name-what-failed]` in Java, `[R:errors-name-what-failed]` in Rust). Never
  throw a string: it has no stack.
* **Catch only what you can handle**, at the narrowest scope (`[R:catch-only-what-you-can-handle]`);
  a library `catch` that logs and continues reports every bug in its `try` as the failure it
  expected.
* **An expected failure can be a value.** Where the caller must handle it — a parse, a lookup —
  return `{ ok: true; value: T } | { ok: false; error: E }`, so the checker forces the handling
  (`[R:a-discriminated-union-ends-in-never]`), and keep exceptions for the unexpected.

`@typescript-eslint/only-throw-error` refuses throwing a non-Error, and
`use-unknown-in-catch-callback-variable` applies the same discipline to `.catch(...)` callbacks.

Failure-mode check, for every handler: **what can actually arrive in this binding, and what does
the handler do if it is not an Error?**
