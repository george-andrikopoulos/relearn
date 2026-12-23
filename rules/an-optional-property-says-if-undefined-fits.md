+++
tag = "R:an-optional-property-says-if-undefined-fits"
title = "Write `?: T | undefined` in a public type when undefined is allowed"
error_class = "Publishing an options type with `name?: T` when the code accepts `undefined` too, so that a caller with `exactOptionalPropertyTypes` cannot pass a value that may be undefined; or reading such options with a spread, so that a given `undefined` replaces the default"
home = { kind = "domain", name = "typescript" }
created = "2026-12-23"
origin = "codified"
source = "Commits radix-ui primitives 4a49a343; react-router fc85db63; floating-ui 73c1f762; better-auth 2f6ca3f37; typescript-eslint 716b7833e; TanStack query 6c067817d; redux-toolkit ff237714 -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearn/optional-takes-undefined + lint:relearn/defaults-by-spread", uncovered = "a public type whose name does not say that it holds options", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had changed code for it: most of them their published types, and redux-toolkit the reading side."
+++

`timeout?: number` says that the property may be missing. Whether it may also be there with the value
`undefined` depends on a flag of the **caller's** project.

```ts
interface Options { timeout?: number; label?: string | undefined }
declare const given: number | undefined;

start({ label: undefined });    // compiles everywhere
start({ timeout: given });      // error TS2379 for a caller with exactOptionalPropertyTypes

({ ...{ timeout: 30 }, ...{ timeout: undefined } }).timeout        // undefined, not 30
```

* **In a type that others import, write `?: T | undefined`** wherever `undefined` means the same as missing.
  Without the flag the two forms are equal, so nobody loses anything.
* **Write `?: T` only when the two differ**, as in a patch, where missing means "leave it" and a value of
  `undefined` would mean "clear it".
* **Turn the flag on in the library itself.** Only then does its own gate see what those callers see.
* **Fill defaults by destructuring**: `const { timeout = 30 } = options` gave 30 for missing and for
  `undefined`. A spread of the options over the defaults did not.
* **To pass a value on, leave the property out**: `...(n !== undefined && { timeout: n })` compiles under the
  flag.

Failure-mode check: **what happens when a caller passes this property with the value `undefined`, in the types
and at run time?**

The flag itself is in `[R:a-bundler-strips-types-it-never-checks]`.
