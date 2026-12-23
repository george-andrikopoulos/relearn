+++
tag = "R:a-date-string-says-its-zone"
title = "A Date is an instant: parse only strings that state their offset, and do calendar arithmetic deliberately"
error_class = "Constructing dates from strings without an offset, where `new Date(\"2026-12-12\")` is read as UTC midnight but `new Date(\"2026-12-12T00:00\")` as local midnight, using the zero-based month of `new Date(y, m, d)`, or doing calendar arithmetic in milliseconds -- so a date shifts by a day for every user west of UTC, December becomes January, and 'add one day' across a daylight-saving change is off by an hour"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/date-names-its-zone + pack-property:text-with-no-offset-is-refused", uncovered = "the month that counts from 0, and a day taken as 24 hours", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. The language's date parser picks UTC or local time from the shape of the string, so two inputs that differ only by a time component land on different days, and the difference shows only on a machine in a different zone from the one the code was written on."
+++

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
