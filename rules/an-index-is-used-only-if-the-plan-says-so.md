+++
tag = "R:an-index-is-used-only-if-the-plan-says-so"
title = "Read the query plan: a function, a wrong leading column or a `LIKE` leaves the index unused"
error_class = "Adding an index and assuming the query uses it, when a function on the column, a filter that skips the index's first column or a type mismatch makes it scan the table -- unnoticed on a hundred test rows -- or leaving a foreign key's child column with no index at all"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite EXPLAIN QUERY PLAN; SQLite Foreign Key Support, section 3; PostgreSQL 19 documentation, Constraints, Foreign Keys -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, SQLite 3.55.0 and MySQL 9.7.4, and the PostgreSQL 18 release notes, 2026-12-23"
status = { kind = "partial", by = "lint:Relearn_RL10 + pack-test:law:no_scan + pack-test:schema:foreign_key_with_no_index_on_the_child", uncovered = "a query whose plan no test pins", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: `date(at) = ?` scanned where a range on `at` searched, an index on (a, b) was not used for b alone, and `LIKE 'ab%'` scanned under the default collation."
+++

```sql
WHERE date(at) = '2026-01-01'                         -- SCAN
WHERE at >= '2026-01-01' AND at < '2026-01-02'        -- SEARCH ... USING INDEX
```

* **Leave the column bare** and move the work to the other side. If you must filter on `lower(email)`,
  index that expression.
* **An index on `(a, b)` serves `a`, and `a` with `b`.** Do not count on it for
  `b` alone. PostgreSQL from 18, and SQLite once `ANALYZE` has run, can skip through it when `a` has few
  different values (5 in a test on PostgreSQL); with many the table is scanned. Put the columns
  tested with `=` first, then the range.
* **Index every foreign key's child column.** Neither SQLite nor PostgreSQL does it for you (MySQL
  does), and each delete of a parent scans the child table without it: on PostgreSQL, 100 deletes over
  300,000 child rows took 2.9 s without the index and 2 ms with it.
* **Look at the plan on data of a real size.** `EXPLAIN QUERY PLAN` in SQLite; `EXPLAIN (ANALYZE, BUFFERS)` in
  PostgreSQL, which **runs** the statement, so wrap a write in a transaction and roll it back.
* **A scan of a small table is correct.** Do not force an index there.
* **Pin a plan that matters with a test** that fails on `SCAN` for the named query.
* **Each index slows every write.** Drop one that nothing uses.

Failure-mode check: **what does the plan say, on how many rows?**
