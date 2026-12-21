+++
tag = "R:a-constraint-admits-null"
title = "`CHECK` and `UNIQUE` let null through: say `NOT NULL` as well"
error_class = "Trusting `CHECK (amount > 0)` to refuse a missing amount, or `UNIQUE (user_id, deleted_at)` to refuse a second live row, when a check that evaluates to null passes and two nulls count as different"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, Constraints; SQLite documentation, table constraints -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: null went into a column with `CHECK (x > 0)`, and the pair (1, null) went twice into a table unique on both columns."
+++

* **Write `NOT NULL` first, then the check.** `amount INTEGER NOT NULL CHECK (amount > 0)`.
* **For "one live row per user", use a partial unique index**, which says exactly that:

```sql
CREATE UNIQUE INDEX one_live_booking ON booking (shift_id) WHERE cancelled_at IS NULL;
```

* **To count nulls as equal**, PostgreSQL 15 and later take `UNIQUE NULLS NOT DISTINCT`. Elsewhere put a
  unique index on an expression that replaces the null.
* **A foreign key with a null is not checked either.** If the parent is required, say `NOT NULL`.
* **Where the program owns the set of allowed values**, keep that set in one place and parse on read
  (`[R:one-home-per-rule]`). A check constraint that repeats an enum is a second home that needs a
  migration for each change.
* **Test the constraint by breaking it**: one insert per constraint that must be refused, and one of them
  with a null.

Failure-mode check: **which insert proves that this constraint refuses anything?**
