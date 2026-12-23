+++
tag = "R:a-callback-receives-more-than-you-named"
title = "Pass an arrow that names its arguments, because the caller may send more than you expect"
error_class = "Passing an existing function straight to `map`, `forEach` or an event API, which also sends the index, the array or an event object, so that an optional parameter receives a value nobody meant -- and that begins to happen when a library adds a parameter"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/bare-callback + lint:max-params", uncovered = "a wrapper typed `(...args: any[])` that passes on more than its caller sent", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, `[\"1\", \"2\", \"3\"].map(parseInt)` gave 1, NaN, NaN."
+++

JavaScript never checks how many arguments a call has. Extra ones are dropped, missing ones are
`undefined`, and neither is an error.

```js
["1", "2", "3"].map(parseInt)              // [1, NaN, NaN]: the index arrives as the radix
["1", "2", "3"].map((s) => parseInt(s, 10))
```

* **Write the arrow** when the function is not yours or has optional parameters. `map(String)` and
  `filter(Boolean)` are safe because each reads only its first argument.
* **An optional parameter added later is a breaking change** for each caller that passed the function
  by name. `map(formatPrice)` works until `formatPrice` takes a currency.
* **Take more than two parameters as one object**: `connect({ host, port, retry })`. A call then cannot
  swap two of them, and a missing one can be named in the error.
* **Refuse a missing required argument at the edge of a library**, where no type checker stands
  between you and the caller: `throw new TypeError("host is required")`.
* **A default applies only to `undefined`**, and not to `null` (`[R:nullish-is-not-falsy]`).

A method passed the same way loses its object as well (`[R:a-method-passed-is-unbound]`).

Failure-mode check, for each function passed by name: **what does the caller send as the second and
third argument, and what would mine do with them?**
