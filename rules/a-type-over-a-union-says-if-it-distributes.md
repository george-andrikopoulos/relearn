+++
tag = "R:a-type-over-a-union-says-if-it-distributes"
title = "Decide whether a type goes over a union member by member"
error_class = "Applying `Omit`, `Pick` or a conditional type to a union without knowing whether it works on each member or on the whole, so that a discriminated union loses its members, or one box of a union becomes a union of boxes"
home = { kind = "domain", name = "typescript" }
created = "2026-12-23"
origin = "codified"
source = "Commits TanStack query f6d92a7a7, router a9d23a46f; vue core 0695c69e; angular e441ff44b4 -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearn/flattened-union", uncovered = "a conditional type that runs for each member where the whole was meant, and an unbounded type parameter", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three organisations had fixed it: TanStack and Vue needed each member, Angular needed the whole."
+++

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
