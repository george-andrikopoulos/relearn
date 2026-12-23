+++
tag = "R:sort-takes-a-comparator"
title = "`sort` compares as strings unless given a comparator, and it reorders in place"
error_class = "Calling `Array.prototype.sort()` without a comparator on numbers or mixed values, which converts each element to a string and compares UTF-16 code units -- so `[10, 9, 1].sort()` is `[1, 10, 9]`, negative numbers and dates order wrongly, and the result looks sorted enough to pass a glance -- or calling `sort` on an array the caller still holds, which it reorders in place"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:@typescript-eslint/require-array-sort-compare + lint:unicorn/no-array-sort + compiler:TS2345", uncovered = "text for people sorted by code unit, and a comparator that contradicts itself", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. The default comparator is right for the examples people test with -- short lowercase words, single-digit numbers -- and wrong from the first two-digit number, so the bug survives the test and ships in the ordering of a real list."
+++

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
