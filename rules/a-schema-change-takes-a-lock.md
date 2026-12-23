+++
tag = "R:a-schema-change-takes-a-lock"
title = "On a live PostgreSQL table, know which lock a change takes, and set a `lock_timeout`"
error_class = "Running `ALTER TABLE`, a plain `CREATE INDEX` or a new constraint on a busy table, which blocks reads or writes for as long as it scans -- or waits behind one slow query while every later query queues up behind it"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, ALTER TABLE, CREATE INDEX and Explicit Locking -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and commits discourse 6820622467; strong_migrations 422c28d, 2026-12-23"
status = { kind = "partial", by = "lint:require-lock-timeout + lint:require-concurrent-index-creation + lint:constraint-missing-not-valid", uncovered = "a backfill in the transaction that holds the lock, and databases other than PostgreSQL", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. On that day it was read and not run. It was run on PostgreSQL 19.0 on 2026-12-23: the locks were read from pg_locks for 34 forms of ALTER TABLE, and a plain SELECT waited behind an ALTER that was itself waiting for an open reader."
+++

* **`ALTER TABLE` takes `ACCESS EXCLUSIVE` unless its documentation says otherwise.** That stops reads
  too. Many forms hold it for a moment only, but it still has to **get** the lock, and everyone who arrives
  while it waits is queued behind it.
* **`SET lock_timeout = '3s'`** before the change, and try again later if it fails. This turns an outage into
  a failed migration.
* **Indexes: `CREATE INDEX CONCURRENTLY`.** The plain form blocks writes until it is done. The concurrent
  one cannot run in a transaction, and it waits for older transactions to end.
* **`lock_timeout` is wrong for that one.** The wait counts as a lock, so the timeout stops the build and
  leaves an invalid index, which slows writes and serves no query. Set it to 0 there. Then drop the index
  before each new try: `CREATE INDEX CONCURRENTLY IF NOT EXISTS` finds the invalid one and reports success.
  Discourse now demands the drop (6820622467).
* **Constraints in two steps**: `ADD CONSTRAINT ... NOT VALID` skips the scan and checks new rows, then
  `VALIDATE CONSTRAINT` scans under a lock that lets reads and writes go on. In between, any update of an old
  row that breaks a check fails, even of another column. From 18 this works for `NOT NULL` as well.
* **A foreign key locks both tables** against writes, the parent too.
* **A column with a constant default does not rewrite the table.** One computed for each row, such as
  `gen_random_uuid()` or `clock_timestamp()`, does. So do an identity or `serial` column, a `STORED` generated
  one, and a change of type, except to a longer `varchar` or to `text`.
* **Do not mix a lock and a backfill** in one transaction. The lock is held until the last row.
* **SQLite is simpler and stricter**: one writer, and a change waits for it like any other write.

Failure-mode check: **what can other sessions not do while this runs, and for how long?**
