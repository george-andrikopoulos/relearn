+++
tag = "R:an-outer-join-is-undone-by-where"
title = "A condition on the right table belongs in `ON`, or the `LEFT JOIN` becomes an inner one"
error_class = "Adding `WHERE right.column = x` to a `LEFT JOIN`, which drops every left row that had no match, the rows the outer join was written to keep -- or counting them with `count(*)`, which gives 1 for a parent with no children"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, Table Expressions, Joined Tables; Aggregate Functions, count -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "partial", by = "lint:Relearn_RL02 + lint:Relearn_RL07 + pack-property:law:lonely_parent_appears", uncovered = "a condition with `OR` or with no table name before the column, in a query with no test", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced: the condition in WHERE lost the order with no items and in ON kept it. For that order `count(*)` was 1 and `count(item.order_id)` was 0."
+++

An unmatched left row has null in every right column, and `null = x` is not true, so `WHERE` drops it.

```sql
SELECT p.id, count(b.id)
FROM practice p
LEFT JOIN booking b ON b.practice_id = p.id AND b.status = 'open'   -- here
WHERE p.active = 1                                                  -- left table only
GROUP BY p.id;
```

* **Conditions on the right table go in `ON`. Conditions on the left table go in `WHERE`.** A left-table
  condition in `ON` removes no rows at all.
* **The exception is `WHERE right.id IS NULL`**, which asks for the unmatched. Test a column that is
  `NOT NULL`, and prefer `NOT EXISTS`.
* **`count(right.id)`, not `count(*)`.**
* **A later inner join undoes it as well**, when it joins on a column of the right table.
* **If you want only matched rows, write `JOIN`**, so the next reader is not misled.

Failure-mode check: **does a left row with no match appear in the result, and with what count?**
