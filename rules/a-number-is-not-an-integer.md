+++
tag = "R:a-number-is-not-an-integer"
title = "A JavaScript number is a double: integers above 2^53 lose digits, and parsing a number is explicit"
error_class = "Treating `number` as an integer type -- holding 64-bit identifiers, database bigints, nanosecond timestamps or large counters in it, or letting `JSON.parse` turn them into numbers -- so values above Number.MAX_SAFE_INTEGER round silently to a neighbouring integer and two distinct IDs compare equal; or converting strings with `Number()`, `parseInt` or unary plus without checking, so `Number(\"\")` is 0, `parseInt(\"12px\")` is 12, and NaN propagates through arithmetic without an error"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/text-to-number + lint:no-restricted-properties + type:TS2345", uncovered = "a database driver that answers a rounded number, and a sum that grows past 2^53", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. The global layer already forbids binary floating point for money; this rule exists because in this language every number is binary floating point, so the same hazard reaches identifiers and counters, and `JSON.parse` applies it to data before any code sees it."
+++

Every `number` is an IEEE 754 double. Integers are exact up to `Number.MAX_SAFE_INTEGER`
(2^53 − 1); above that, not every integer is representable and the value rounds silently.

```ts
JSON.parse('{"id": 9007199254740993}').id   // 9007199254740992: a different ID
```

* **64-bit integers from outside are strings or `bigint`.** Ask the API or driver for string
  IDs (most can emit them), keep identifiers as branded strings
  (`[R:brand-a-domain-identifier]`), and use `bigint` where arithmetic on large integers is
  genuine.
* **Where the sender will not change, read the digits.** The function you pass to `JSON.parse` gets the
  original text as `context.source`, and `JSON.rawJSON` writes it back. It works in Node 24:
  `JSON.parse(s, (k, v, c) => (k === "id" ? c.source : v))`. A plain `JSON.parse` has already rounded.
* **Money is never a `number`**: `[R:money-is-not-a-float]` holds here with no exception —
  integer minor units within the safe range, or a decimal library.
* **Strings become numbers through one function that refuses garbage.** `Number("")` and
  `Number(" ")` are `0`, `parseInt("12px")` is `12`, and `parseInt` without a radix guesses.
  Check `Number.isFinite` or `Number.isSafeInteger` on the result and refuse otherwise, or let
  the schema at the boundary do it (`[R:a-response-is-unknown-until-parsed]`).
* **NaN is not an error.** It is unequal to everything, itself included, and arithmetic on it
  yields `NaN` silently; test with `Number.isNaN`, never `=== NaN`.
* **Division and remainder are not integer operations**: `7 / 2` is `3.5`, and `%` keeps the
  sign of the dividend. Use `Math.trunc` or `Math.floor` deliberately.

Failure-mode check, for every numeric value: **can it exceed 2^53, and if it arrived as text,
what did the parse refuse?**
