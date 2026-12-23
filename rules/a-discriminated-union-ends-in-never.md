+++
tag = "R:a-discriminated-union-ends-in-never"
title = "States are a discriminated union, and every switch over one ends in a never check"
error_class = "Modelling state as a bag of optional fields and booleans -- `{ loading: boolean; error?: string; data?: T }`, `{ success: boolean; data?: T; error?: string }` -- so impossible combinations such as loading with data and an error are representable and every reader must guess which fields go together; or switching over a union without an exhaustiveness check, so a variant added later falls through every switch that does not mention it"
home = { kind = "domain", name = "typescript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:@typescript-eslint/switch-exhaustiveness-check + lint:relearn/state-as-flags + type:TS2345", uncovered = "a chain of `if` with no last arm, and flags whose names the lint does not know", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. TypeScript makes the unrepresentable-state discipline cheaper than any other language in this corpus -- a union of object literals and one helper -- and the optional-field bag is still the shape most commonly written, including in widely copied response-envelope patterns."
+++

```ts
type Fetch<T> =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; error: FetchError }
  | { kind: "loaded"; data: T };

function render(s: Fetch<User>): string {
  switch (s.kind) {
    case "idle": return "";
    case "loading": return "…";
    case "failed": return s.error.message;
    case "loaded": return s.data.name;
    default: return assertNever(s);
  }
}

function assertNever(x: never): never {
  throw new Error(`unhandled variant: ${JSON.stringify(x)}`);
}
```

Each variant carries exactly the fields that exist in that state, so `data` cannot be read
while loading — the checker narrows on `kind` and refuses it. That is
`[R:make-illegal-states-unrepresentable]` in the language where it costs least. The shape it
replaces, `{ success: boolean; data?: T; error?: string }`, has eight combinations and two
meanings, and every reader must remember which.

* **The `default` arm calls `assertNever`.** When every variant is handled, `s` has narrowed to
  `never` and the call compiles. Add a variant and every switch that forgot it is a compile
  error naming the function — the guarantee of Rust's `match`, Java's sealed switch
  (`[R:seal-the-alternatives]`) and Python's `assert_never` (`[R:a-match-ends-in-assert-never]`).
  `@typescript-eslint/switch-exhaustiveness-check` reports the same as a lint.
* **A union of string literals, not an `enum`**, for a closed set of names:
  `type Mode = "read" | "write"` is erased at runtime and narrows the same way. A value of type
  `number` is assignable to a numeric `enum`, which then holds a member that does not exist.
* **No bare boolean for a named state**: `save(true)` is a guess at the call site;
  `save({ overwrite: "yes" })` or a two-member union is not, and a third option later is an
  addition rather than a redesign.

Failure-mode check: **if a variant is added tomorrow, which functions stop compiling — and is
that every one that branches on it?**
