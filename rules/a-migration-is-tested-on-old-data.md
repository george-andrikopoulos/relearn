+++
tag = "R:a-migration-is-tested-on-old-data"
title = "Test a migration on a database that already has rows, from the version before"
error_class = "Testing migrations by building an empty database from the first to the last, where every one passes, so a `NOT NULL` column with no default, a new unique index over duplicates or seed data that never reaches old installations is found in production"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite ALTER TABLE, ADD COLUMN; relearn rule R:seeded-data-needs-a-migration -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on MySQL 9.7.4, 2026-12-23"
status = { kind = "partial", by = "lint:adding-required-field + pack-test:law:upgraded_equals_new", uncovered = "awkward old rows that nobody put into the kept database", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: adding a `TEXT NOT NULL` column with no default was accepted on an empty table and refused on a table with one row, so a suite that migrates an empty database passes. This is the general form of a rule already learned once, in `[R:seeded-data-needs-a-migration]`, where fifteen new rows reached every new database and no existing one."
+++

* **Keep a database file, or a dump, of each released version**, with awkward rows in it: nulls, duplicates,
  the longest text, a deleted parent. The test opens it with the new program and checks the **rows**, not
  only the schema.
* **Compare the two roads.** The schema of an upgraded database must equal that of a new one.
* **Adding a required column is three steps**: add it nullable or with a default that is true, fill it in,
  then require it. A default of 0 or an empty string that means "unknown" is a sentinel
  (`[R:no-sentinel-values]`).
* **MySQL does not even refuse.** `ADD COLUMN x TEXT NOT NULL` on a table with rows fills in empty text, or 0
  for a number, and reports success.
* **Before a new unique index or check, query for the rows that break it**, and decide what happens to them
  in the migration, not in the error handler.
* **New seed rows need a migration of their own**, and must not bring back what a user deleted.
* **A big backfill runs in batches**, each its own transaction, and can be stopped and started.
* **While old and new programs run together, each step must suit both.** Add first, move the readers, and
  remove in a later release.

Failure-mode check: **which databases has this migration been run on, and what was in them?**
