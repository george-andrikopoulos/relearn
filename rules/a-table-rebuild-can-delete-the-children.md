+++
tag = "R:a-table-rebuild-can-delete-the-children"
title = "Rebuilding a SQLite table with foreign keys on can delete its child rows: switch them off first"
error_class = "Changing a SQLite column by copying to a new table, dropping the old and renaming, with foreign keys enforced -- the drop deletes every parent row first, and `ON DELETE CASCADE` empties the child tables, in a migration that succeeds"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite ALTER TABLE, section 7, Making Other Kinds Of Table Schema Changes; SQLite Foreign Key Support, section 5 -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from SQLite ALTER TABLE and a run on SQLite 3.55.0, 2026-12-23"
status = { kind = "partial", by = "pack-test:rust:a_rebuild_keeps_the_children_and_one_that_loses_them_is_undone + pack-test:law:upgraded_equals_new", uncovered = "a migration that another tool runs", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite 3.45.1: a create, copy, drop and rename inside a transaction with foreign keys on kept the parent row and left the child table empty. No error was raised."
+++

SQLite can add, rename and drop a column in place, and from 3.53 also set or drop `NOT NULL` and add or drop
a `CHECK`. For a type, `UNIQUE`, a foreign key or `STRICT`, the table is rebuilt. SQLite documents the
order, and it matters:

```sql
PRAGMA foreign_keys = OFF;          -- outside the transaction, or it does nothing
BEGIN IMMEDIATE;
CREATE TABLE shift_new (...) STRICT;
INSERT INTO shift_new (id, starts_at) SELECT id, starts_at FROM shift;
DROP TABLE shift;
ALTER TABLE shift_new RENAME TO shift;
-- recreate every index, trigger and view that the old table had
PRAGMA foreign_key_check;           -- any row here: ROLLBACK
COMMIT;
PRAGMA foreign_keys = ON;           -- and read it back
```

* **What the `DROP` does follows `ON DELETE`.** With `CASCADE` the children are deleted, and with `SET NULL`
  they lose their parent, both with no error. With neither, the drop is refused, and a script that goes on
  after the error commits a half-made change.
* **Make the new table, then rename it to the old name.** Renaming the old one out of the way first
  repoints the other tables' references at it (reproduced).
* **Name the columns in the copy.** `SELECT *` depends on their order.
* **A migration runner that opens its transaction before your file runs has made the first line useless.**
  Check that it has a way to switch this off.
* **Indexes and triggers go with the dropped table.** Compare `sqlite_schema` before and after.
* **Count the rows in every child table before and after**, in the migration's test.

Failure-mode check: **how many child rows were there before, and how many now?**
