+++
tag = "R:readonly-is-a-compile-time-promise"
title = "`readonly` and `as const` are compile-time and shallow: share data immutably, and copy deliberately"
error_class = "Treating `readonly`, `Readonly<T>`, `ReadonlyArray` or `as const` as protection at runtime, or a spread `{ ...obj }` or `[...arr]` as an independent copy -- so a mutable alias elsewhere, an assertion, or a nested object changes data another part of the program holds, a function mutates the array it was passed, and a copied state object shares its nested arrays with the original"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/shared-after-copy + lint:no-param-reassign + type:TS2540", uncovered = "a shallow copy that another function changes, and a second reference that is not read-only", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. The language's immutability markers read like guarantees and are checks on one reference's view, erased at runtime and shallow at compile time; the spread that looks like a copy is one level deep, so the mutation they were meant to prevent passes through both."
+++

JavaScript passes objects by reference, and every cheap copy it makes is one level deep.
TypeScript's immutability markers are checks on one reference's view of a value — erased at
runtime, and shallow at compile time.

```ts
const config: Readonly<Config> = load();
config.limits.max = 99;          // compiles: Readonly is shallow
const next = { ...state };
next.items.push(item);           // mutates state.items as well
```

* **Do not mutate parameters.** Return a new value: `[...xs, x]`, `xs.toSorted()`,
  `xs.toSpliced()`, `{ ...o, field }`. The in-place methods — `sort`, `reverse`, `splice`,
  `push` — change the caller's array. Typing a parameter `readonly T[]` makes the checker
  refuse them.
* **Deep immutability is declared deeply**: a `DeepReadonly<T>` type, `as const` on literals
  (deep for the literal), and `Object.freeze` only where runtime enforcement is wanted —
  knowing `freeze` is shallow too.
* **An independent copy says how deep.** `structuredClone(x)` copies nested data, though not
  functions or class prototypes; a spread copies one level. For state updates, copy along the
  path that changes and share the rest.
* **`readonly` does not survive an alias.** A `readonly T[]` can be assigned from a `T[]` that
  someone else still mutates; the promise is about this reference, not the object.

`[R:a-copy-is-one-level-deep]` is the same discipline in Python.

Failure-mode check, for every object that crosses a function boundary: **if anything mutates a
nested value through either reference, who else sees it?**
