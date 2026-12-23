+++
tag = "R:json-drops-what-it-cannot-say"
title = "JSON.stringify silently drops or changes what JSON cannot hold, so convert on purpose"
error_class = "Sending or storing a value through `JSON.stringify` and expecting it back, when undefined fields and functions vanish, NaN becomes null, a Map, a Set or an Error becomes `{}`, a Date returns as a string and a BigInt throws -- or using a JSON round trip as a deep copy"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:TS2322 + lint:no-restricted-properties + pack-property:what-was-sent-comes-back", uncovered = "a logger or another library that calls `JSON.stringify` for you", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, `JSON.stringify(new Error(\"boom\"))` gave `{}`, a Map and a Set gave `{}`, and a BigInt threw a TypeError."
+++

| Value | After `JSON.stringify` |
|---|---|
| `undefined` or a function, in an object | the key is gone |
| the same, in an array | `null` |
| `NaN`, `Infinity` | `null` |
| `Map`, `Set`, `Error` | `{}` |
| `Date` | a string, and it stays one after `JSON.parse` |
| `BigInt`, or a cycle | throws a `TypeError` |

Only the last row says that anything is wrong. An error logged as `{}` is the most common loss.

* **Convert at the edge, by name**: `[...map]`, `date.toISOString()`, `String(id)`. The other side
  parses it back (`[R:a-response-is-unknown-until-parsed]`).
* **Log an error by its fields**: `{ name, message, stack, cause }`, or a logger that knows errors.
* **Send `null` where absence has a meaning.** `{ email: undefined }` arrives as no key, which an
  update may read as "leave it".
* **Copy with `structuredClone`**, which keeps a `Date`, a `Map`, a `Set` and cycles, and throws on a
  function.
* **Never hash or compare JSON text** unless the keys are in a fixed order. Two equal objects can
  differ in it.

Failure-mode check, for each `JSON.stringify`: **what comes back from `JSON.parse`, for every type of
field in it?**
