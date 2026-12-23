+++
tag = "R:an-aggregate-over-nothing-is-null"
title = "`sum` over no rows is null, and a grouped query over no rows is no row at all"
error_class = "Reading `sum`, `max` or `avg` as a number when nothing matched, so a new account's balance is null and every sum built on it is null too -- or expecting a zero for each group when a group with no rows does not appear"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, Aggregate Functions; SQLite Built-in Aggregate Functions -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "partial", by = "lint:Relearn_RL03 + pack-test:law:answers_with_no_data", uncovered = "`max`, `min` and `avg` in a query with no test", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced: `sum` over an empty set returned null, the same query with GROUP BY returned no rows, and `avg` over 1 and null returned 1.0."
+++

* **`COALESCE(sum(x), 0)`** where zero is the true answer. For `max`, `min` and `avg` there usually is no
  answer, so read the null into an optional type and say so.
* **Null spreads through arithmetic.** `balance - NULL` is null, and a check that compares it passes
  (`[R:a-constraint-admits-null]`).
* **`count` is the only one that gives 0.** `count(*)` counts rows and `count(x)` counts rows where `x` is
  not null.
* **`avg(x)` leaves the nulls out of both halves.** If they mean zero, average `COALESCE(x, 0)`.
* **To report a zero for each day or practice, start from the list of them** and left join the facts
  (`[R:an-outer-join-is-undone-by-where]`).
* **In SQLite `total(x)` gives 0.0**, a float: not for money.

Failure-mode check: **what does this return on the first day, before there is any data?**
