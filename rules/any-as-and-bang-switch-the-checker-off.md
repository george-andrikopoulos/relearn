+++
tag = "R:any-as-and-bang-switch-the-checker-off"
title = "`any`, `as` and `!` switch the checker off where they appear: use unknown and narrow"
error_class = "Using `any`, a type assertion (`x as User`, `as unknown as T`) or a non-null assertion (`x!`) to make an error go away -- so the checker accepts a claim nobody verified, the `any` spreads silently to everything computed from it, and the failure the checker would have reported arrives at runtime as 'cannot read properties of undefined' far from the assertion that caused it"
home = { kind = "domain", name = "typescript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:@typescript-eslint/no-explicit-any + lint:@typescript-eslint/no-unsafe-type-assertion + lint:@typescript-eslint/no-non-null-assertion", uncovered = "whether the reason beside a disabled lint is true", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. Each of the three is the shortest edit that turns a red underline green, which is why an assistant reaches for them; the rule exists because the edit removes the check rather than satisfying it, and nothing records that it did."
+++

Each of the three is the programmer telling the checker to stop:

* **`any`** opts a value out of checking, and everything derived from it: `x.foo.bar()` on an
  `any` is an `any`, unchecked. It spreads without a trace — a function returning `any` makes
  every caller's variable `any`. Use **`unknown`** for a value whose type is not yet known; it
  accepts anything and allows nothing until narrowed by `typeof`, `in`, a class check, a
  type guard or a schema parse.
* **`as T`** is not a conversion and not a check. It compiles to nothing; the value is
  whatever it was. `JSON.parse(s) as Config` is a claim about a string nobody has looked at
  (`[R:a-response-is-unknown-until-parsed]`). Where the checker should confirm that a value
  fits a type without widening it, use `satisfies` (4.9+), which checks and keeps the precise
  type.
* **`x!`** asserts non-null. When it is wrong, the program reads a property of `undefined` at
  that line or later. Narrow instead: an early return, `??` with a real default, or a thrown
  error naming what was missing.

`as const` is not in this list: it narrows rather than asserts, and it is checked.

The type-aware lints hold this mechanically: `@typescript-eslint/no-explicit-any`; the
`no-unsafe-assignment`, `no-unsafe-member-access`, `no-unsafe-call` and `no-unsafe-return`
family, which follows an `any` that arrived from a library; `no-non-null-assertion`; and
`consistent-type-assertions` with `assertionStyle: "never"` where a codebase can afford it.

Failure-mode check, for every assertion: **what verified this claim, and what happens at
runtime when it is false?**
