+++
tag = "R:a-join-multiplies-before-it-sums"
title = "Joining one row to two lists multiplies them: aggregate each side before joining"
error_class = "Joining a parent to two child tables and summing one of them, so each amount is counted once for every row of the other -- a total that is too big, looks plausible, and is right in any test with one row on each side -- then hiding it with DISTINCT"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, Table Expressions, Joined Tables -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, 2026-12-23"
status = { kind = "partial", by = "lint:Relearn_RL05 + pack-property:law:unrelated_row_changes_nothing", uncovered = "one join that multiplies the sum of its own left table, in a query with no test", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced: an order with items of 10 and 20 and two notes summed to 60, not 30."
+++

```sql
-- each item once per note
SELECT o.id, sum(i.amount) FROM orders o
JOIN item i ON i.order_id = o.id JOIN note n ON n.order_id = o.id GROUP BY o.id;

SELECT o.id, i.total, n.notes FROM orders o
LEFT JOIN (SELECT order_id, sum(amount) AS total FROM item GROUP BY order_id) i ON i.order_id = o.id
LEFT JOIN (SELECT order_id, count(*)    AS notes FROM note GROUP BY order_id) n ON n.order_id = o.id;
```

* **Know how many rows each join gives per row on its left.** At most one: fine. Many, once: fine if that
  is what is being counted. Many, twice: wrong.
* **In the second form an order with no items has a null total**, not 0. Say `coalesce(i.total, 0)`
  (`[R:an-aggregate-over-nothing-is-null]`).
* **`SELECT DISTINCT` and `sum(DISTINCT x)` are not repairs.** The second drops two items that honestly
  cost the same.
* **To ask only whether a related row exists, use `EXISTS`**, which cannot multiply anything.
* **Test with two rows on every side**, and unequal amounts. One row on each side proves nothing
  (`[R:evidence-must-discriminate]`).

Failure-mode check: **for one parent row, how many rows leave this join?**
