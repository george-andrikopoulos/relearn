+++
tag = "R:a-migration-runs-whole-or-not-at-all"
title = "A migration and its version number commit together, and a shipped one never changes"
error_class = "Running a migration file statement by statement with no transaction, so a failure halfway leaves some tables made and the version unmoved, and the next start fails on the first line -- or editing a migration that some database has already run"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite Transaction; PostgreSQL 19 documentation, CREATE INDEX; SQLite PRAGMA user_version -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and commit discourse 6820622467, 2026-12-23; for the lock, commits dbmate e1ae745, sea-orm c453c64e, knex e6d5873c, golang-migrate 7208a16, sqlx 0e56a91b and flyway 4a185ebcd, and a run on PostgreSQL 18.7, 2026-12-23"
status = { kind = "partial", by = "pack-property:law:every_fault_can_be_repeated + pack-test:rust:eight_programs_starting_together_migrate_once", uncovered = "a migration that is edited after a database has run it", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: a script of three statements that failed on its second left the first table behind. The same script between BEGIN and COMMIT, rolled back, left nothing."
+++

* **One transaction holds the changes and the new version.** SQLite and PostgreSQL can both roll back
  schema changes. MySQL commits at each one, so there keep one change to a migration.
* **After an error the transaction may still be open.** Roll it back explicitly, and stop the program: do not
  serve requests on a schema you could not reach.
* **A migration is frozen once any database but yours has run it.** Fix it with the next one. Store a hash of
  each and refuse to start when a past one has changed.
* **Refuse a database newer than the program**, with a message that says so. The old program does not know
  what the new columns mean.
* **Two copies starting together must not both migrate.** Take the write lock, then read the version again:
  a list of pending migrations that was made before the lock is old.
* **Release that lock on failure too**, and hold it in a session of its own where a migration builds an index
  `CONCURRENTLY`. That build waits for every open transaction, so with the lock in an open transaction it
  waited until its timeout. With the lock in an idle session it ran.
* **Take a backup first, and try restoring it once.** A down-migration cannot bring back a dropped column.
* **What cannot run in a transaction gets a migration of its own**, written so it can be run again:
  PostgreSQL's `CREATE INDEX CONCURRENTLY`, which can leave an invalid index behind. Start with
  `DROP INDEX CONCURRENTLY IF EXISTS`. `IF NOT EXISTS` is not that: it accepts the invalid index and the
  migration is recorded as done.

Failure-mode check: **if the power fails at the third statement, what does the next start do?**
