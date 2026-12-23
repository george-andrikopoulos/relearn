+++
tag = "R:brand-a-domain-identifier"
title = "A domain identifier is a branded type with one constructor, because structural typing treats an alias as the same type"
error_class = "Declaring `type UserId = string` or `type Cents = number` and expecting the checker to keep them apart, when TypeScript compares types by structure and an alias is only a second name -- so an OrderId is passed where a UserId belongs, cents are added to dollars, and arguments swapped at a call site compile without a warning"
home = { kind = "domain", name = "typescript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/primitive-alias + lint:relearn/mixed-brands + type:TS2345", uncovered = "two parameters typed plainly `string`, which a caller can swap", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. The Rust layer's newtype rule does not survive structural typing as written: the obvious transcription, a type alias, is accepted by the checker and protects nothing, so a reader holding both disciplines needs the TypeScript form stated rather than inferred."
+++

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
