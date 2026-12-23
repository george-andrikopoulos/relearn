+++
tag = "R:a-response-is-unknown-until-parsed"
title = "Data from outside the program is unknown until a schema parses it, and the type is derived from the schema"
error_class = "Annotating or asserting the result of `JSON.parse`, `response.json()`, `localStorage`, a message event, environment variables or a database driver as a domain type -- `const user: User = await res.json()` -- so the type describes what the code hopes arrived, a missing or renamed field becomes `undefined` deep in the program, and a hand-written type and a separate validator, where there is one, drift apart"
home = { kind = "domain", name = "typescript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:no-restricted-syntax + lint:no-restricted-properties + lint:relearn/claimed-type", uncovered = "a package that declares a type it does not check, and a schema that is wrong", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. `JSON.parse` and `response.json()` return `any`, so the declaration `const user: User = ...` compiles with no assertion visible at all: it is the one boundary where the unchecked claim does not even look like a cast."
+++

`JSON.parse` returns `any`, and so do `response.json()` and most drivers. Assigning the result
to a typed variable is an assertion with the syntax of a declaration: the checker accepts it,
and nothing checks the data.

`[R:parse-dont-validate]` at this boundary means a schema, run once, that produces the typed
value or refuses:

```ts
const User = z.object({ id: z.string(), name: z.string(), age: z.number().int() });
type User = z.infer<typeof User>;

const user = User.parse(await res.json());   // throws, naming the field, if the shape is wrong
```

* **Derive the type from the schema; never write both.** A hand-written `interface User`
  beside a separate validator is two copies of one fact (`[R:one-home-per-rule]`), and the
  first field added to one and not the other is accepted by the checker and missed at runtime.
  zod, valibot and ArkType all infer the type from the schema; choose one per codebase and
  price it (`[R:price-every-dependency]`).
* **What crosses in is `unknown`**: `JSON.parse(s) as unknown`, then parse. The
  `no-unsafe-assignment` lint catches the `any` before it is annotated away.
* **The environment is a boundary too.** An environment variable is `string | undefined`. Parse
  the configuration once at startup into a typed object and fail with a message naming the
  variable, rather than reading the environment across the codebase.
* **Parse into domain types, not only the wire shape** — brands, ranges and unions are applied
  here (`[R:brand-a-domain-identifier]`), so the interior never checks again.

Failure-mode check, for every value that entered from outside: **what ran on the data itself
before the program trusted its type?**
