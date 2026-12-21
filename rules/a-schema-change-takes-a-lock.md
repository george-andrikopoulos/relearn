+++
tag = "R:a-schema-change-takes-a-lock"
title = "On a live PostgreSQL table, know which lock a change takes, and set a `lock_timeout`"
error_class = "Running `ALTER TABLE`, a plain `CREATE INDEX` or a new constraint on a busy table, which blocks reads or writes for as long as it scans -- or waits behind one slow query while every later query queues up behind it"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, ALTER TABLE, CREATE INDEX and Explicit Locking -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. This one was read and not run: no PostgreSQL server was available here. The statements are from the documentation for version 19."
+++

* **`ALTER TABLE` takes `ACCESS EXCLUSIVE` unless its documentation says otherwise.** That stops reads
  too. Many forms hold it for a moment only, but it still has to **get** the lock, and everyone who arrives
  while it waits is queued behind it.
* **`SET lock_timeout = '3s'`** before the change, and try again later if it fails. This turns an outage into
  a failed migration.
* **Indexes: `CREATE INDEX CONCURRENTLY`.** The plain form blocks writes until it is done. The concurrent
  one cannot run in a transaction, and if it fails it leaves an invalid index to drop.
* **Constraints in two steps**: `ADD CONSTRAINT ... NOT VALID` skips the scan and checks new rows, then
  `VALIDATE CONSTRAINT` scans under a lock that lets reads and writes go on.
* **A column with a constant default does not rewrite the table.** One computed for each row, such as
  `gen_random_uuid()` or `clock_timestamp()`, does. So does a change of type, mostly.
* **Do not mix a lock and a backfill** in one transaction. The lock is held until the last row.
* **SQLite is simpler and stricter**: one writer, and a change waits for it like any other write.

Failure-mode check: **what can other sessions not do while this runs, and for how long?**
