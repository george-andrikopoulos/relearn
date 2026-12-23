+++
tag = "R:a-write-checks-how-many-rows-it-changed"
title = "An `UPDATE` that matched nothing succeeds: check the count, and put the condition in it"
error_class = "Treating a successful `UPDATE` or `DELETE` as done when it matched no row, because the id was wrong or another request got there first -- or running one with a missing or wrong WHERE and changing them all"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, UPDATE, Outputs -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "partial", by = "lint:unused_must_use + lint:Relearn_RL09 + pack-test:law:nothing_matched_is_reported", uncovered = "a count that is read and not compared with the number that was meant", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced: an update of a missing id reported 0 rows and no error, and `v = v - 80 WHERE v >= 80` on 50 changed 0 rows and left it alone."
+++

* **Name the count you expect.** For one row, anything but 1 is an error with the id in it. In code, make
  the helper that runs a write return the count and mark it as must-use.
* **Put the business condition in the statement**, and let the count be the answer:

```sql
UPDATE shift SET booked_by = ?1 WHERE id = ?2 AND booked_by IS NULL;   -- 1: yours. 0: taken.
```

  That needs no earlier read, so there is no gap for someone else to act in
  (`[R:a-read-then-write-is-one-transaction]`).
* **`RETURNING` gives you the row as it was written** and saves a second read.
* **By hand, start with `BEGIN`**, run the `SELECT count(*)` with the same `WHERE`, then the write, compare
  the two numbers, and only then commit.
* **MySQL counts rows changed, not rows matched, by default**, so writing the same value reports 0.

Failure-mode check: **what does the caller see if this matched no row, and if it matched them all?**
