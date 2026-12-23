+++
tag = "R:not-in-with-a-null-matches-nothing"
title = "`NOT IN` over a set holding one null returns no rows: use `NOT EXISTS`"
error_class = "Filtering with `NOT IN (SELECT ...)`, or with `<>`, over a nullable column -- one null makes the whole `NOT IN` null, so every row is dropped, and `status <> 'done'` leaves out the rows with no status"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, Subquery Expressions, NOT IN -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "partial", by = "lint:Relearn_RL01 + lint:CV05 + pack-property:law:unrelated_row_changes_nothing", uncovered = "`<>` over a column that can be null", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: `5 NOT IN (1, 2, NULL)` returned nothing where the NOT EXISTS form returned the row, and `v <> 1` over 1, 2 and null returned only 2."
+++

A comparison with null is neither true nor false, and `WHERE` keeps only true.

```sql
-- one order with a null customer_id, and this finds nobody
SELECT id FROM customer WHERE id NOT IN (SELECT customer_id FROM orders);

SELECT id FROM customer c
WHERE NOT EXISTS (SELECT 1 FROM orders o WHERE o.customer_id = c.id);
```

* **`NOT EXISTS` for "has none"**, always. It is right whether or not the column can be null today.
* **Say what a null means in any `<>` or `NOT`.** `IS DISTINCT FROM` compares nulls as values; it is in
  PostgreSQL, and in SQLite from 3.39 (`IS NOT` in any version).
* **`= NULL` is never true.** Use `IS NULL`. A bound parameter that is null has the same problem.
* **Make the column `NOT NULL`** unless absence means something, and then write down what it means
  (`[R:a-constraint-admits-null]`).

Failure-mode check: **what does this filter do with a row where the column is null?**
