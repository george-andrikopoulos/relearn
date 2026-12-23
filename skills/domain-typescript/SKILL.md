---
name: domain-typescript
description: "Engineering discipline for working in typescript. Covers: a bundler strips types it never checks; a declaration depends on what it names; a discriminated union ends in never; a response is unknown until parsed; a type over a union says if it distributes; an optional property says if undefined fits; any as and bang switch the checker off; brand a domain identifier; each export names its types; test the javascript you ship"
---

# domain: typescript rules

## Types are checked by tsc in the gate, in strict mode; the bundler only strips them [R:a-bundler-strips-types-it-never-checks]

> Partly held by compiler:TS2322 + compiler:TS18047 + compiler:TS2532 where the controls pack is installed; whether the gate runs `tsc`, and a hand-written declaration file is held by this instruction alone, and without the pack so is the whole rule.

TypeScript's types exist only for the checker. The tools that turn `.ts` into running
JavaScript — esbuild, swc, Vite, Bun, `tsx`, Node's own type stripping — remove the
annotations and emit what is left. They do not check. A program full of type errors builds,
bundles and runs.

* **`tsc --noEmit` runs in the gate**, over the whole project, and fails the build —
  alongside the bundler, not instead of it. An editor's diagnostics are advice to whoever has
  the file open.
* **`"strict": true`, plus two flags that it does not include**: `noUncheckedIndexedAccess`
  (an array element or record lookup is `T | undefined`, which is what it is at runtime) and
  `exactOptionalPropertyTypes` (an optional property may be absent, not set to `undefined`:
  `[R:an-optional-property-says-if-undefined-fits]`).
  Without `strictNullChecks` every type silently includes `null` and `undefined`, and most of
  the other rules in this set hold nothing.
* **Write `strict` down.** It is on by default since TypeScript 6 and was off in 5, so without it the same
  file is checked in one place and not in the other.
* **Keep TypeScript 6 beside 7 for the type-aware lints.** typescript-eslint 8.76 and 8.77 stop with an
  error on TypeScript 7. Oxlint with `--type-aware` runs without it.
* **Suppressions are counted.** `// @ts-ignore` silences whatever error is on the next line,
  including one introduced later; `// @ts-expect-error` fails once the error it expects is
  gone, so it cannot outlive its reason. Use the second, with the reason beside it, and lint
  the first away (`@typescript-eslint/ban-ts-comment`).
* **`skipLibCheck` skips every declaration file**, your own included. Keep hand-written
  types in `.ts` source, where they are checked.

This is `[R:guarantee-needs-a-reader]` for a language whose reader is optional by design;
`[R:a-type-hint-is-checked-or-it-is-a-comment]` is the same rule in Python.

Failure-mode check: **if I introduce a type error now, which command in the gate fails?**

## Ship every type that your declaration files name [R:a-declaration-depends-on-what-it-names]

> Partly held by pack-detector:type-not-installed + pack-detector:user-build:TS2307 + pack-detector:user-build:TS2591 where the controls pack is installed; a declared version range that allows a version with other types is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits socket.io 07cbe151; vite 57916a476; material-ui 135d00a409; polaris ef4d6da91; vue core 11c2ad4a; hono eb9c1126; nest 40adeb15f; solid fb4e637a; TanStack query be3746f06 -- read 2026-12-23.

A declaration file is code for the user's compiler. What it imports must be installed on the user's machine.

```ts
// node_modules/lib-dep/dist/index.d.ts, where nothing installs the types of "ws"
import type { Socket } from "ws";
export declare function connect(): Socket;

connect().anything.at.all;      // in the user's code
```

With `skipLibCheck: false` this gave `TS2307: Cannot find module 'ws'`. With `skipLibCheck: true` it
compiled without a word, because `Socket` had become `any`. This ran with TypeScript 7.1.2.

* **Put `@types/x` in `dependencies`** when a declaration names a type of `x`. It is not a development tool.
* **Make it an optional peer dependency** when the user should choose the version, as vite does for
  `@types/node`.
* **Or do not name it.** hono wrote the few members out, so that its types need no DOM library.
* **Look for what you did not write**: a `/// <reference types>` that the compiler added, and re-exports of a
  file that `stripInternal` emptied.
* **Test the package from outside.** Run `npm pack`, install the file in an empty project, and run `tsc` with
  `skipLibCheck: false`. Inside your own repository every development package is there.

Failure-mode check: **for each import in the published `.d.ts` files, which entry of `package.json` installs
it for the user?**

The same test for the code is `[R:test-the-javascript-you-ship]`.

## States are a discriminated union, and every switch over one ends in a never check [R:a-discriminated-union-ends-in-never]

> Partly held by lint:@typescript-eslint/switch-exhaustiveness-check + lint:relearn/state-as-flags + type:TS2345 where the controls pack is installed; a chain of `if` with no last arm, and flags whose names the lint does not know is held by this instruction alone, and without the pack so is the whole rule.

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

## Data from outside the program is unknown until a schema parses it, and the type is derived from the schema [R:a-response-is-unknown-until-parsed]

> Partly held by lint:no-restricted-syntax + lint:no-restricted-properties + lint:relearn/claimed-type where the controls pack is installed; a package that declares a type it does not check, and a schema that is wrong is held by this instruction alone, and without the pack so is the whole rule.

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

## Decide whether a type goes over a union member by member [R:a-type-over-a-union-says-if-it-distributes]

> Partly held by lint:relearn/flattened-union where the controls pack is installed; a conditional type that runs for each member where the whole was meant, and an unbounded type parameter is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits TanStack query f6d92a7a7, router a9d23a46f; vue core 0695c69e; angular e441ff44b4 -- read 2026-12-23.

`Omit` sees the union as one object and keeps only the common properties. A conditional type on a bare
parameter does the opposite: it runs once for each member.

```ts
type Result =
  | { status: "ok"; id: string; data: number }
  | { status: "failed"; id: string; error: string };

type Plain = Omit<Result, "id">;                    // { status: "ok" | "failed" }: data is gone

type DistributiveOmit<T, K extends PropertyKey> = T extends unknown ? Omit<T, K> : never;
type Kept = DistributiveOmit<Result, "id">;         // still two members, still narrows

type Each<T>  = T extends string ? { text: T } : { value: T };       // a union of boxes
type Whole<T> = [T] extends [string] ? { text: T } : { value: T };   // one box of a union
```

* **Use a distributive form for a union with a tag.** `Pick`, `Omit` and `interface X extends Omit<...>` all
  flatten it. A mapped type over `keyof T`, such as `Partial`, keeps the members.
* **Put both sides in square brackets when the union belongs to the value**, as in
  `FormControl<string | number>`.
* **Expect `never` from `never`.** A distributive type has no member to run on, so `Each<never>` is `never`.
* **Write a type test with a union in it.** With a single type both forms look right.

Failure-mode check: **what does this type give for `A | B`, and is that what the value is?**

A tagged union is worth keeping for `[R:a-discriminated-union-ends-in-never]`.

## Write `?: T | undefined` in a public type when undefined is allowed [R:an-optional-property-says-if-undefined-fits]

> Partly held by lint:relearn/optional-takes-undefined + lint:relearn/defaults-by-spread where the controls pack is installed; a public type whose name does not say that it holds options is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits radix-ui primitives 4a49a343; react-router fc85db63; floating-ui 73c1f762; better-auth 2f6ca3f37; typescript-eslint 716b7833e; TanStack query 6c067817d; redux-toolkit ff237714 -- read 2026-12-23.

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

## `any`, `as` and `!` switch the checker off where they appear: use unknown and narrow [R:any-as-and-bang-switch-the-checker-off]

> Partly held by lint:@typescript-eslint/no-explicit-any + lint:@typescript-eslint/no-unsafe-type-assertion + lint:@typescript-eslint/no-non-null-assertion where the controls pack is installed; whether the reason beside a disabled lint is true is held by this instruction alone, and without the pack so is the whole rule.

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

## A domain identifier is a branded type with one constructor, because structural typing treats an alias as the same type [R:brand-a-domain-identifier]

> Partly held by lint:relearn/primitive-alias + lint:relearn/mixed-brands + type:TS2345 where the controls pack is installed; two parameters typed plainly `string`, which a caller can swap is held by this instruction alone, and without the pack so is the whole rule.

`[R:newtype-liberally]` does not survive structural typing as written. A type alias is another
name for the same type: `type UserId = string` accepts every string, and a function taking
`(user: UserId, order: OrderId)` accepts its arguments in either order.

The newtype here is a **brand**: an intersection with a property no ordinary value has. It is
erased at runtime, so it costs nothing — unlike Java's wrapper
(`[R:a-wrapper-type-is-not-free-here]`).

```ts
declare const brand: unique symbol;
type Brand<T, B extends string> = T & { readonly [brand]: B };

export type UserId = Brand<string, "UserId">;
export function UserId(s: string): UserId {
  if (!/^u_[a-z0-9]{12}$/.test(s)) throw new TypeError(`not a user id: ${s}`);
  return s as UserId;   // the one assertion, inside the one constructor
}
```

* **The constructor holds the only `as`.** Everywhere else a `UserId` is obtained by calling
  it — `[R:parse-dont-validate]`, with the brand as the witness that the check ran. A module
  exporting the type and its constructor and nothing else is as close as TypeScript comes to a
  private field (`[R:private-fields-only]`).
* **Brand units as well as identifiers**: `Cents`, `Millis`, `Bytes`. A `number` meaning three
  different things is three types.
* **Apply brands where data is parsed** (`[R:a-response-is-unknown-until-parsed]`); schema
  libraries support it, so the brand is attached at the same point the data is checked.
* **A brand is a compile-time fact only.** At runtime the value is a plain string, so a brand
  never replaces checking data from outside, and a JSON round trip loses it.

Failure-mode check, for every primitive in a signature: **if a caller swaps two of these
arguments, does it still compile?**

## Name the types in every entry of `exports` [R:each-export-names-its-types]

> Partly held by pack-detector:attw:UntypedResolution + pack-detector:attw:InternalResolutionError + pack-detector:publint:EXPORTS_TYPES_SHOULD_BE_FIRST where the controls pack is installed; an entry whose types are found and describe something else is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits jose 5a6d8f0; effect 713e29a37; hono 26084dbd; svelte eaa9ffa33; angular da056a1fe2; sequelize 23a0cb45; socket.io 605de78d; deno d1cdf65b1, a way round for such packages -- read 2026-12-23.

Once `package.json` has `exports`, a modern resolver no longer reads the `types` field at the top.

```json
{ "types": "./dist/index.d.ts",
  "exports": { ".": { "import": "./dist/esm.js" } } }
```

Under `nodenext` the import gave `TS7016: Could not find a declaration file`, and the compiler added that
there are types which it could not reach through `exports`. The old resolver found them.

* **Put `types` into each entry, and put it first.** Conditions are tried in order. TypeScript 5.9 and 7.1
  still found it when it stood last in my test, but Deno needed a special case for such packages.
* **Do it for every sub-path**, patterns such as `"./locales/*"` too.
* **Write the extension inside declaration files.** With `export * from "./thing"` in the `.d.ts` the name was
  missing under `nodenext` (`TS2305`), and `skipLibCheck` hid the reason. Under `bundler` it worked.
* **Give each format its own declarations** when you ship both: `import` with `.d.mts`, `require` with
  `.d.cts`. One ES module declaration for both gave `TS1471` on `require` under `node16`.
* **Check the packed file**: `npx @arethetypeswrong/cli --pack .` reported this package as "No types" for
  `node16` and `bundler`, and as fine for `node10`.

Failure-mode check: **does each entry of `exports` resolve to types under `nodenext` and under `bundler`?**

What Node itself loads is `[R:test-the-javascript-you-ship]`.

## Tests and type checks run against the module resolution and the output that production runs [R:test-the-javascript-you-ship]

> Partly held by compiler:TS2307 + pack-detector:import-not-found + pack-detector:does-not-load where the controls pack is installed; a path that only runs after start-up, and an entry that is not the main one is held by this instruction alone, and without the pack so is the whole rule.

`[R:verify-through-production-path]`: in a TypeScript project the production path is the
emitted JavaScript, loaded by the runtime's module resolver, with dependencies installed from
the lockfile. The test runner usually runs none of that: it transforms each file on the fly,
resolves imports with its own resolver and configuration, and — like every transformer — does
not type-check (`[R:a-bundler-strips-types-it-never-checks]`).

The breaks this lets through are configuration:

* **Path aliases** (`"paths"` in `tsconfig.json`) are a checker feature. `tsc` does not rewrite
  them in its output and Node does not read `tsconfig.json`, so `import "@/db"` works in the
  editor and in tests and fails under `node dist/main.js` unless the build or the
  `package.json` `imports` field provides it.
* **ESM resolution needs the extension.** Under `"module": "nodenext"` a relative import is
  written with `.js`, even in a `.ts` file; leaving it off type-checks under a looser
  `moduleResolution` and fails at runtime.
* **ESM and CommonJS interop** — a default import of a CommonJS package, `require` of an
  ESM-only one — behaves differently under a transformer's helpers and under Node.

So:

* **One `moduleResolution` for every tool**: `nodenext` for code Node runs, `bundler` only when a
  bundler produces what ships, and the test runner reads the same configuration.
* **A smoke test runs the built artefact.** Build exactly as the release does, start it, and
  exercise one real path. A library is packed (`npm pack`) and imported from a scratch project,
  which is how its users will meet it.
* **`tsc --noEmit` is its own stage**, because the test run proves nothing about types.

Failure-mode check: **which file and which resolver does production load — and did any test go
through them?**

<!-- relearn:generated v0.8.0 sha256=6c386ae16dcecbecb57a9a6436d82d16117064dd8d50f5a64202a06fcf2750f6 rules=R:a-bundler-strips-types-it-never-checks,R:a-declaration-depends-on-what-it-names,R:a-discriminated-union-ends-in-never,R:a-response-is-unknown-until-parsed,R:a-type-over-a-union-says-if-it-distributes,R:an-optional-property-says-if-undefined-fits,R:any-as-and-bang-switch-the-checker-off,R:brand-a-domain-identifier,R:each-export-names-its-types,R:test-the-javascript-you-ship -- DO NOT EDIT; regenerate with `relearn build` -->
