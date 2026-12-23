+++
tag = "R:nullish-is-not-falsy"
title = "Default with `??` and compare with `===`: falsy is not the same as absent"
error_class = "Writing `x || fallback`, `if (!x)` or loose `==` comparisons to mean 'no value', when 0, NaN, an empty string and false are valid values and `==` coerces across types -- so a quantity of 0 takes the default, an empty string is treated as missing, `\"0\" == 0` is true, and the branch taken depends on a coercion table nobody consulted"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:@typescript-eslint/prefer-nullish-coalescing + lint:@typescript-eslint/strict-boolean-expressions + lint:eqeqeq", uncovered = "one absent value in the codebase, and a `?.` that hides a missing value", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. `||` was the only defaulting operator for most of the language's history, so it is the idiom in most existing code and most training text, and it is wrong for the more common question -- was a value supplied -- whenever zero or empty is legitimate."
+++

`||` falls back on any falsy value: `0`, `NaN`, `""`, `false`, `null`, `undefined`. `??` falls
back only on `null` and `undefined`. The first is right when emptiness is the question, and
wrong for "was it supplied", which is the more common one.

```ts
const retries = opts.retries || 3;   // retries: 0 becomes 3
const retries = opts.retries ?? 3;   // 0 stays 0
```

* **Defaults use `??`, and `??=` to assign.** `@typescript-eslint/prefer-nullish-coalescing`
  finds the `||` that should be `??`.
* **Comparisons use `===` and `!==`** (`eqeqeq`). `==` applies abstract equality —
  `"" == 0`, `"0" == 0` and `[] == false` are all true — so the result depends on both
  operands' runtime types.
* **Conditions test what they mean**: `items.length === 0`, `name !== undefined`, `count > 0`,
  not `!items.length` or `if (name)`. `@typescript-eslint/strict-boolean-expressions` refuses a
  non-boolean condition and forces the explicit test.
* **One absent value per codebase.** Optional properties are `undefined`; `null` only where an
  external API returns it, converted at the boundary. Two representations of nothing means
  every check must test both (`[R:no-sentinel-values]`).
* **Optional chaining accepts absence at every step.** `a?.b?.c` yields `undefined` quietly
  when `a` is missing; where a missing `a` is a bug, that hides it. Use `?.` where absence is
  expected, not to quiet the checker.

`[R:truthiness-is-not-presence]` is the same hazard in Python.

Failure-mode check: **can this value legitimately be 0, "" or false — and if it is, which branch
runs?**
