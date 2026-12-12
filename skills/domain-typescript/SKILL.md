---
name: domain-typescript
description: "Engineering discipline for working in typescript. Covers: a bundler strips types it never checks; a caught value is unknown; a date string says its zone; a dictionary is a map; a discriminated union ends in never; a method passed is unbound; a number is not an integer; a response is unknown until parsed; any as and bang switch the checker off; brand a domain identifier; every promise is awaited or handled; nullish is not falsy; readonly is a compile time promise; sort takes a comparator; test the javascript you ship"
---

# domain: typescript rules

## Types are checked by tsc in the gate, in strict mode; the bundler only strips them [R:a-bundler-strips-types-it-never-checks]

TypeScript's types exist only for the checker. The tools that turn `.ts` into running
JavaScript — esbuild, swc, Vite, Bun, `tsx`, Node's own type stripping — remove the
annotations and emit what is left. They do not check. A program full of type errors builds,
bundles and runs.

* **`tsc --noEmit` runs in the gate**, over the whole project, and fails the build —
  alongside the bundler, not instead of it. An editor's diagnostics are advice to whoever has
  the file open.
* **`"strict": true`, plus two flags `strict` does not include**: `noUncheckedIndexedAccess`
  (an array element or record lookup is `T | undefined`, which is what it is at runtime) and
  `exactOptionalPropertyTypes` (an optional property may be absent, not set to `undefined`).
  Without `strictNullChecks` every type silently includes `null` and `undefined`, and most of
  the other rules in this set hold nothing.
* **Suppressions are counted.** `// @ts-ignore` silences whatever error is on the next line,
  including one introduced later; `// @ts-expect-error` fails once the error it expects is
  gone, so it cannot outlive its reason. Use the second, with the reason beside it, and lint
  the first away (`@typescript-eslint/ban-ts-comment`).
* **`skipLibCheck` skips every declaration file**, your own included. Keep hand-written
  types in `.ts` source, where they are checked.

This is `[R:guarantee-needs-a-reader]` for a language whose reader is optional by design;
`[R:a-type-hint-is-checked-or-it-is-a-comment]` is the same rule in Python.

Failure-mode check: **if I introduce a type error now, which command in the gate fails?**

## A caught value is unknown: narrow it, chain the cause, and throw Errors that name what failed [R:a-caught-value-is-unknown]

`throw` accepts any value, so a `catch` binding has no type the checker can promise. With
`useUnknownInCatchVariables` (part of `strict` since 4.4) it is `unknown`, which is the truth;
`catch (e: any)` puts the lie back.

```ts
try {
  await charge(order);
} catch (err) {
  if (err instanceof CardDeclined) return retryLater(order);
  throw new OrderFailed(order.id, { cause: err });   // keeps the original and its stack
}
```

* **Narrow before reading.** `instanceof` for your own classes, `err instanceof Error` before
  `.message`; anything else is reported as the unknown value it is (`String(err)`), not
  dereferenced.
* **Chain with `cause`** (ES2022): `new Error(message, { cause })`. Node and browser consoles
  print the chain; without it the original stack is gone and the log shows only the wrapper.
* **Throw `Error` subclasses that name the failure**, with the values as properties and `name`
  set, so a handler branches on the class and reads fields rather than matching a message
  (`[R:exceptions-name-what-failed]` in Java, `[R:errors-name-what-failed]` in Rust). Never
  throw a string: it has no stack.
* **Catch only what you can handle**, at the narrowest scope (`[R:catch-only-what-you-can-handle]`);
  a library `catch` that logs and continues reports every bug in its `try` as the failure it
  expected.
* **An expected failure can be a value.** Where the caller must handle it — a parse, a lookup —
  return `{ ok: true; value: T } | { ok: false; error: E }`, so the checker forces the handling
  (`[R:a-discriminated-union-ends-in-never]`), and keep exceptions for the unexpected.

`@typescript-eslint/only-throw-error` refuses throwing a non-Error, and
`use-unknown-in-catch-callback-variable` applies the same discipline to `.catch(...)` callbacks.

Failure-mode check, for every handler: **what can actually arrive in this binding, and what does
the handler do if it is not an Error?**

## A Date is an instant: parse only strings that state their offset, and do calendar arithmetic deliberately [R:a-date-string-says-its-zone]

A JavaScript `Date` is a count of milliseconds since the epoch — an instant, with no zone of its
own. Every method that formats or decomposes it applies UTC or the *machine's* local zone, and
the string parser chooses between them by the shape of the string:

```ts
new Date("2026-12-12")         // date-only ISO form: UTC midnight
new Date("2026-12-12T00:00")   // date-time with no offset: LOCAL midnight
new Date(2026, 11, 12)         // local; month 11 is December
```

Displayed in New York, the first is 11 December.

* **Strings that cross a boundary carry an offset**: ISO 8601 with `Z` or `+hh:mm`. Anything
  else goes through a function that decides its zone explicitly and refuses ambiguity
  (`[R:a-response-is-unknown-until-parsed]`); never hand an arbitrary string to `new Date()`,
  whose parsing of non-ISO forms is implementation-defined.
* **A calendar date is not an instant.** A birthday or a due date has no time and no zone; keep
  it as `"2026-12-12"` (a branded string, `[R:brand-a-domain-identifier]`) or a plain-date type,
  not as a `Date` at midnight somewhere.
* **Arithmetic in the right unit.** Durations in milliseconds; calendar steps — next month, the
  same time tomorrow — through a calendar-aware API: `Temporal` where the runtime provides it,
  otherwise a date library, because where daylight saving applies a day is not always
  86,400,000 ms.
* **Elapsed time uses `performance.now()`**, which is monotonic, not differences of
  `Date.now()`, which jumps when the clock is corrected.

`[R:a-datetime-carries-its-zone]` is the Python form.

Failure-mode check, for every date: **is this an instant or a calendar date, and in which zone
will this line interpret it?**

## Keyed data whose keys come from outside is a Map, never a plain object [R:a-dictionary-is-a-map]

A plain object inherits from `Object.prototype`. Used as a dictionary, its key space already
holds `constructor`, `toString` and `hasOwnProperty`, and assigning to `obj["__proto__"]`
changes the object's prototype instead of storing a key.

```ts
const counts: Record<string, number> = {};
counts[word] = (counts[word] ?? 0) + 1;          // word "constructor": starts from a function

const counts = new Map<string, number>();
counts.set(word, (counts.get(word) ?? 0) + 1);   // any string is just a key
```

The serious form is **prototype pollution**: a deep merge or a path-setter given keys from
outside, such as `__proto__.isAdmin`, writes onto `Object.prototype`, and every object in the
process gains the property.

* **`Map` for keys you do not control**: every string is a key, iteration follows insertion
  order, `size` is exact, and `get` returns `T | undefined` honestly.
* **Where an object is required** — a JSON payload, say — create it with `Object.create(null)`,
  test membership with `Object.hasOwn`, and reject `__proto__`, `constructor` and `prototype` in
  any merge or path-set.
* **An index signature hides misses.** `Record<string, T>` claims every lookup returns `T`; with
  `noUncheckedIndexedAccess` it says `T | undefined`, which is the truth
  (`[R:a-bundler-strips-types-it-never-checks]`).
* **A `Record` over a closed key union** — `Record<"read" | "write", Handler>` — is fine and
  checked: those keys are yours.

Failure-mode check, for every object indexed by a value from outside: **what happens when the
key is `__proto__`?**

## States are a discriminated union, and every switch over one ends in a never check [R:a-discriminated-union-ends-in-never]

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

## A method passed as a value loses its `this`: pass an arrow, or bind it [R:a-method-passed-is-unbound]

In JavaScript `this` is decided by how a function is called. `obj.method()` passes `obj`;
`const f = obj.method; f()` passes `undefined` in strict-mode code, which every module and class
body is; and an event emitter passes itself. A method reference carries no memory of the object
it came from.

```ts
class Uploader {
  private count = 0;
  onDone() { this.count++; }
}
const u = new Uploader();
queue.on("done", u.onDone);           // this is the emitter: it increments the emitter's count
queue.on("done", () => u.onDone());   // this is u
```

* **Pass an arrow that calls the method**, or `u.onDone.bind(u)`. Where the listener must be
  removed later, keep the bound function: removal needs the same reference.
* **Methods meant to be passed around are arrow-function properties**
  (`onDone = () => { this.count++; };`): bound per instance, at the cost of one function per
  instance instead of one on the prototype.
* **Declare `this` where a function depends on it**: a `this: Uploader` parameter makes the
  checker refuse a call that would bind it wrongly.

`@typescript-eslint/unbound-method` reports a method reference passed where its `this` would be
lost.

Failure-mode check, for every method reference that is not called on the spot: **what will
`this` be when it runs?**

## A JavaScript number is a double: integers above 2^53 lose digits, and parsing a number is explicit [R:a-number-is-not-an-integer]

Every `number` is an IEEE 754 double. Integers are exact up to `Number.MAX_SAFE_INTEGER`
(2^53 − 1); above that, not every integer is representable and the value rounds silently.

```ts
JSON.parse('{"id": 9007199254740993}').id   // 9007199254740992: a different ID
```

* **64-bit integers from outside are strings or `bigint`.** Ask the API or driver for string
  IDs (most can emit them), keep identifiers as branded strings
  (`[R:brand-a-domain-identifier]`), and use `bigint` where arithmetic on large integers is
  genuine. `JSON.parse` has no bigint mode, so a field that may exceed 2^53 must arrive as a
  string.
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

## Data from outside the program is unknown until a schema parses it, and the type is derived from the schema [R:a-response-is-unknown-until-parsed]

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

## `any`, `as` and `!` switch the checker off where they appear: use unknown and narrow [R:any-as-and-bang-switch-the-checker-off]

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

## Every promise is awaited, returned or explicitly handled, and an async callback is never given to code that ignores it [R:every-promise-is-awaited-or-handled]

A promise nobody awaits is work nobody waits for and a failure nobody hears. Node terminates
the process on an unhandled rejection by default (since version 15); a browser logs it and
carries on. Neither is a decision the code made.

```ts
items.forEach(async (i) => { await save(i); });   // forEach ignores the promises: returns at once
await Promise.all(items.map((i) => save(i)));     // waits for all; the first rejection rejects

try { save(item); } catch { /* never runs: the rejection happens later */ }
```

* **`await` it, `return` it, or end it in a `.catch` that handles the error.** A deliberate
  fire-and-forget is written `void work().catch(report)`, so the decision and the error path
  are both on the page.
* **`forEach` and most event APIs ignore a returned promise.** Use `for … of` with `await` for
  sequential work, `Promise.all` over `map` for concurrent work, and `Promise.allSettled` when
  every outcome is wanted — its results are values to check, not exceptions.
* **Bound the concurrency.** `Promise.all` over ten thousand items starts ten thousand requests
  at once; use a limiter (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`).
* **Cancellation is passed, not implied**: an `AbortSignal` threaded through to `fetch` and
  timers, because a promise cannot be cancelled from outside.

The type-aware lints hold this exactly: `@typescript-eslint/no-floating-promises` (a promise
left unhandled in a statement) and `no-misused-promises` (a promise-returning function where a
void callback or a condition is expected). Turn both on, and fail the gate on them.

Failure-mode check, for every call that returns a promise: **who waits for this, and where does
its rejection go?**

## Default with `??` and compare with `===`: falsy is not the same as absent [R:nullish-is-not-falsy]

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

## `readonly` and `as const` are compile-time and shallow: share data immutably, and copy deliberately [R:readonly-is-a-compile-time-promise]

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

## `sort` compares as strings unless given a comparator, and it reorders in place [R:sort-takes-a-comparator]

The default comparator converts elements to strings and compares them by UTF-16 code units. For
plain ASCII strings that is roughly alphabetical; for everything else it is wrong in a way that
looks almost right.

```ts
[10, 9, 1].sort()                              // [1, 10, 9]
[10, 9, 1].toSorted((a, b) => a - b)           // [1, 9, 10]; the original is untouched
names.toSorted((a, b) => a.localeCompare(b))   // human order, locale-aware
```

* **Always pass a comparator.** Numbers: `(a, b) => a - b` (for finite numbers; compare bigints
  with `<`). Strings shown to people: `localeCompare` or a shared `Intl.Collator`. Dates: compare
  `getTime()`. Records: compare a key, and break ties explicitly so the order is total.
* **`toSorted` (ES2023) returns a new array**; `sort` reorders the one it was given, which the
  caller may still be using (`[R:readonly-is-a-compile-time-promise]`).
* **A comparator returns negative, zero or positive, consistently.** One returning a boolean,
  `(a, b) => a > b`, is not a comparator, and engines may produce any order from it.
* **Order by an explicit rank** where order carries meaning — severity, priority — never by the
  incidental string form of a value (`[R:order-by-explicit-rank]`).

`@typescript-eslint/require-array-sort-compare` refuses `sort()` and `toSorted()` without a
comparator.

Failure-mode check, for every sort: **what does this compare — and for numbers, negative values
or accented names, is that the order I meant?**

## Tests and type checks run against the module resolution and the output that production runs [R:test-the-javascript-you-ship]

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

<!-- relearn:generated v0.1.0 sha256=0a7cba0ece5a6e9e7c9b705f805fbadbd5cd566465e799172dce7b6007032873 rules=R:a-bundler-strips-types-it-never-checks,R:a-caught-value-is-unknown,R:a-date-string-says-its-zone,R:a-dictionary-is-a-map,R:a-discriminated-union-ends-in-never,R:a-method-passed-is-unbound,R:a-number-is-not-an-integer,R:a-response-is-unknown-until-parsed,R:any-as-and-bang-switch-the-checker-off,R:brand-a-domain-identifier,R:every-promise-is-awaited-or-handled,R:nullish-is-not-falsy,R:readonly-is-a-compile-time-promise,R:sort-takes-a-comparator,R:test-the-javascript-you-ship -- DO NOT EDIT; regenerate with `relearn build` -->
