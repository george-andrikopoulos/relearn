+++
tag = "R:plain-javascript-can-be-type-checked"
title = "Plain JavaScript can still be checked: turn on checkJs and write the types in JSDoc"
error_class = "Leaving a JavaScript codebase with no checker because it has no TypeScript, so that a misspelled property is `undefined`, a wrong argument is converted, and both reach production, when the same compiler reads JavaScript without any build step"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "compiler:TS2551 + compiler:TS2345 + compiler:TS7006", uncovered = "whether the gate runs `tsc`, and a value that a package types as `any`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. TypeScript, run over one JavaScript file with a JSDoc type, reported a string passed for a number and a misspelled property. Both ran on Node 24 without an error."
+++

```js
// @ts-check
/** @param {number} n */
export function twice(n) { return n * 2; }

twice("4");                                 // error: string is not assignable to number
const o = { retries: 1 };  o.retires = 2;   // error: property 'retires' does not exist
```

Without the first line, both run, and the second quietly adds a property.

* **Start with `// @ts-check`** in the files that matter most, then set `allowJs`, `checkJs` and
  `noEmit` in a `tsconfig.json` for the rest. The code that ships does not change.
* **Run it in the gate** as `tsc --noEmit`, not only in an editor
  (`[R:a-bundler-strips-types-it-never-checks]`).
* **Write types where values cross**: exported functions and what enters from outside. Inference does
  the rest.
* **Share a type** with `@typedef`, or import one: `/** @import { Order } from "./types.js" */`.
* **Lint as well.** ESLint's recommended set finds what types do not: a variable that nothing reads, a `case` that
  falls through, a condition that is always true.
* **For a new program of any size, propose TypeScript.** Choose JSDoc where a build step is not
  wanted: a script, a small library, a page with no bundler.

Failure-mode check: **if I misspell a property name now, which command fails?**
