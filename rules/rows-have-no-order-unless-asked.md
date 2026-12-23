+++
tag = "R:rows-have-no-order-unless-asked"
title = "Without `ORDER BY` on a unique key, any order and any page can come back"
error_class = "Taking the first row, a page or the latest entry from a query with no `ORDER BY`, or one that ties -- it returns insertion order for months, then an index is added or the table grows and pages repeat and skip rows"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, Sorting Rows, and LIMIT and OFFSET -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, 2026-12-23"
status = { kind = "partial", by = "lint:AM09 + lint:Relearn_RL06 + pack-property:law:pages_show_each_row_once + lint:pages-with-no-last-key-py", uncovered = "an order put together by a function, and the first row of a query with no `LIMIT`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: `ORDER BY s LIMIT 2` over four tied rows returned ids 1 and 2, and after an index was added the same query returned 4 and 3."
+++

* **End every `ORDER BY` with a unique column**: `ORDER BY created_at DESC, id DESC`. Any `LIMIT`,
  `OFFSET` or "first row" needs it.
* **Page by the last key seen, not by `OFFSET`.** An insert between two pages moves every row, and a large
  offset reads and throws away everything before it.

```sql
SELECT id, created_at FROM event
WHERE (created_at, id) < (?1, ?2)
ORDER BY created_at DESC, id DESC LIMIT 50;
```

* **The page key is `NOT NULL`.** A row whose `created_at` is null compares as unknown and is on no page.
* **An `ORDER BY` in a subquery or a view does not order the outer query.**
* **"The latest row per group" needs a rule for ties**: `row_number() OVER (PARTITION BY g ORDER BY at DESC,
  id DESC)`, then keep 1.
* **Clocks tie and go backwards.** If order matters, store a sequence.
* **In a test, compare sets, or sort first**, unless order is the thing under test.

Failure-mode check: **if two rows tie here, which one comes first, and who decided that?**
