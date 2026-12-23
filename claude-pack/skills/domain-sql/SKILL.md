---
name: domain-sql
description: "Engineering discipline for working in sql. Covers: a column type is a hint unless strict; a constraint admits null; a foreign key is checked only if switched on; a join multiplies before it sums; a long name is cut without an error; a migration is tested on old data; a migration runs whole or not at all; a read then write is one transaction; a schema change takes a lock; a statement has a limit on its parameters; a table rebuild can delete the children; a value is bound never spliced; a write checks how many rows it changed; a write transaction says so at the start; an aggregate over nothing is null; an index is used only if the plan says so; an outer join is undone by where; not in with a null matches nothing; postgres text refuses the nul; replace is a delete; rows are locked in one order; rows have no order unless asked; search text is escaped for like"
---

# domain: sql rules

## In SQLite a column's type is a hint: create every table `STRICT` [R:a-column-type-is-a-hint-unless-strict]

> Partly held by lint:clippy::disallowed_methods + pack-test:schema:not_strict where the controls pack is installed; dates, booleans and decimals kept as `TEXT` or `INTEGER`, which each reader has to parse is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite STRICT Tables; SQLite Quirks, Double-quoted String Literals Are Accepted -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

```sql
CREATE TABLE shift (
    id        INTEGER PRIMARY KEY,
    starts_at TEXT    NOT NULL,      -- RFC 3339, UTC
    pay_pence INTEGER NOT NULL
) STRICT;
```

* **`STRICT` on every new table**, from SQLite 3.37. It still converts what converts without loss, so
  `'12'` becomes 12, and refuses the rest.
* **It is chosen at creation.** An existing table has to be rebuilt
  (`[R:a-table-rebuild-can-delete-the-children]`), and its bad values found first with
  `SELECT id FROM t WHERE typeof(n) <> 'integer'`.
* **Strict types are still only five.** There is no date, boolean or decimal, so write the format in a
  comment and parse on read (`[R:parse-dont-validate]`). Money is whole units
  (`[R:money-is-not-a-float]`).
* **Single quotes for strings, double quotes for names.** Compile or configure SQLite with double-quoted
  strings off where you can (`SQLITE_DBCONFIG_DQS_DML` and `SQLITE_DBCONFIG_DQS_DDL`).

Failure-mode check: **what stops a string being stored in this number column?**

## `CHECK` and `UNIQUE` let null through: say `NOT NULL` as well [R:a-constraint-admits-null]

> Partly held by pack-test:schema:null_passes_the_unique + pack-test:schema:null_passes_the_check where the controls pack is installed; a unique index on an expression, and a composite foreign key with one null column is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, Constraints; SQLite documentation, table constraints -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on SQLite 3.55.0, PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23.

* **Write `NOT NULL` first, then the check.** `amount INTEGER NOT NULL CHECK (amount > 0)`.
* **For "one live row per user", use a partial unique index**, which says exactly that:

```sql
CREATE UNIQUE INDEX one_live_booking ON booking (shift_id) WHERE cancelled_at IS NULL;
```

* **In SQLite a `PRIMARY KEY` admits null too**, any number of times, unless it is `INTEGER`, or the table is
  `STRICT` or `WITHOUT ROWID`. MySQL has no partial index: use a unique index on an expression that is null
  for the rows to leave out.
* **To count nulls as equal**, PostgreSQL 15 and later take `UNIQUE NULLS NOT DISTINCT`. Elsewhere put a
  unique index on an expression that replaces the null.
* **A foreign key with a null is not checked either.** If the parent is required, say `NOT NULL`.
* **Where the program owns the set of allowed values**, keep that set in one place and parse on read
  (`[R:one-home-per-rule]`). A check constraint that repeats an enum is a second home that needs a
  migration for each change.
* **Test the constraint by breaking it**: one insert per constraint that must be refused, and one of them
  with a null.

Failure-mode check: **which insert proves that this constraint refuses anything?**

## SQLite ignores foreign keys unless each connection switches them on [R:a-foreign-key-is-checked-only-if-switched-on]

> Partly held by lint:clippy::disallowed_methods + pack-test:schema:orphan where the controls pack is installed; another program that opens the same file is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite Foreign Key Support, sections 2 and 3 -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23.

* **One function opens every connection**, runs `PRAGMA foreign_keys = ON`, **reads it back**, and refuses
  to continue if it is not 1. A pragma that a build does not know is ignored in silence.
* **Never inside a transaction.** Set it straight after opening.
* **Settings that live on the connection**: `foreign_keys`, `busy_timeout`, `synchronous`. A pool must
  set them on every connection it makes. `journal_mode = WAL` lives in the file.
* **After any bulk load or rebuild, run `PRAGMA foreign_key_check`.** It lists the orphans that are there
  already; switching the pragma on does not look for them.
* **Test it through the program's own way of opening the database** by inserting an orphan and expecting a
  refusal (`[R:verify-through-production-path]`).
* **Other databases have switches too.** MySQL takes `SET foreign_key_checks = 0` for a session, and a MyISAM
  table accepts the clause and ignores it. PostgreSQL skips the check under
  `session_replication_role = replica` and, from 18, for a constraint made `NOT ENFORCED`. `NOT VALID` does
  check every new row, and leaves the old ones.

Failure-mode check: **which connections to this file did not go through that function?**

## Joining one row to two lists multiplies them: aggregate each side before joining [R:a-join-multiplies-before-it-sums]

> Partly held by lint:Relearn_RL05 + pack-property:law:unrelated_row_changes_nothing where the controls pack is installed; one join that multiplies the sum of its own left table, in a query with no test is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, Table Expressions, Joined Tables -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, 2026-12-23.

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

## Keep generated names inside the database's limit, and keep them different [R:a-long-name-is-cut-without-an-error]

> Partly held by lint:Relearn_RL12 where the controls pack is installed; a name that a program or an ORM puts together is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits gorm 26663ab; mikro-orm 1987833d, 5b866fab; rails 3682aa1016; dbt-core c3b5b88cd; prisma 71b946c49; django 6bdc3c58b6, a5c49174b9; alembic bd07706; typeorm b55a417e, for Oracle's limit; sequelize 5c3b4e3b, for a savepoint -- read 2026-12-23.

PostgreSQL keeps 63 bytes of a name. It cuts the rest and says so in a notice, which a driver seldom shows.
MySQL and Oracle refuse the name with an error.

```sql
CREATE INDEX t_customer_shipping_address_verification_requested_at_customer_idx ON t (a);
-- stored as t_customer_shipping_address_verification_requested_at_customer_
CREATE INDEX IF NOT EXISTS t_customer_shipping_address_verification_requested_at_customer_id2 ON t (b);
-- NOTICE: relation "..." already exists, skipping      and there is no index on b
```

* **Give each index and constraint a short name by hand** in a migration.
* **Where the name is generated, cut it yourself and add a short hash** of the whole name.
* **Count bytes, not characters.** One letter can be more than one byte.
* **Check column aliases.** Two long ones came back as two columns with the same name, and a map keeps one
  of them.
* **Compare with the cut name** when you ask the catalog whether something exists. A name bound as text is
  not cut.
* **Know the limit of each database you support.** It is 63 bytes in PostgreSQL, 64 characters in MySQL, and
  30 bytes in old Oracle versions.

Failure-mode check: **which generated name in this schema is longer than 63 bytes?**

Tool names have the same trouble: `[R:a-tool-name-is-short-and-unique]`.

## Test a migration on a database that already has rows, from the version before [R:a-migration-is-tested-on-old-data]

> Partly held by lint:adding-required-field + pack-test:law:upgraded_equals_new where the controls pack is installed; awkward old rows that nobody put into the kept database is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite ALTER TABLE, ADD COLUMN; relearn rule R:seeded-data-needs-a-migration -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on MySQL 9.7.4, 2026-12-23.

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

## A migration and its version number commit together, and a shipped one never changes [R:a-migration-runs-whole-or-not-at-all]

> Partly held by pack-property:law:every_fault_can_be_repeated + pack-test:rust:eight_programs_starting_together_migrate_once where the controls pack is installed; a migration that is edited after a database has run it is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite Transaction; PostgreSQL 19 documentation, CREATE INDEX; SQLite PRAGMA user_version -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and commit discourse 6820622467, 2026-12-23; for the lock, commits dbmate e1ae745, sea-orm c453c64e, knex e6d5873c, golang-migrate 7208a16, sqlx 0e56a91b and flyway 4a185ebcd, and a run on PostgreSQL 18.7, 2026-12-23.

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

## A decision and the write it leads to belong in one transaction, or in one statement [R:a-read-then-write-is-one-transaction]

> Partly held by pack-property:law:two_at_once_add_up where the controls pack is installed; decisions that no test makes two callers take at once is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, Transaction Isolation -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23.

In order of preference:

1. **One statement**: `SET v = v - ?1 WHERE id = ?2 AND v >= ?1`, and check the count
   (`[R:a-write-checks-how-many-rows-it-changed]`).
2. **A constraint that makes the bad outcome impossible**: a unique index on the slot, or a
   check that the balance is not negative. It holds for every program that writes there.
3. **A lock taken with the read**: `SELECT ... FOR UPDATE` in PostgreSQL, `BEGIN IMMEDIATE` in SQLite
   (`[R:a-write-transaction-says-so-at-the-start]`).
4. **A version column**: `WHERE id = ?1 AND version = ?2`, and a retry when the count is 0.

* **`BEGIN` alone is not enough.** PostgreSQL's default is Read Committed, where each statement sees the
  latest commit, so the check can be stale by the write.
* **A higher level is not the same promise everywhere.** PostgreSQL at Repeatable Read refuses the second
  write with 40001. MySQL at Repeatable Read, its default, accepts it, and the first is lost.
* **`SELECT ... FOR UPDATE` locks rows that exist.** For "no booking overlaps this one" there is nothing to
  lock, and it needs a constraint or SERIALIZABLE.
* **Never call another service inside the transaction.** It holds the lock for as long as they take.

Failure-mode check: **if two requests run this line by line in step, what is the final value?**

## On a live PostgreSQL table, know which lock a change takes, and set a `lock_timeout` [R:a-schema-change-takes-a-lock]

> Partly held by lint:require-lock-timeout + lint:require-concurrent-index-creation + lint:constraint-missing-not-valid where the controls pack is installed; a backfill in the transaction that holds the lock, and databases other than PostgreSQL is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, ALTER TABLE, CREATE INDEX and Explicit Locking -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and commits discourse 6820622467; strong_migrations 422c28d, 2026-12-23.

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

## A list bound one parameter per item has a limit: send an array, or send it in parts [R:a-statement-has-a-limit-on-its-parameters]

> Partly held by type:E0716 + pack-test:law:takes_a_long_list where the controls pack is installed; whether the program should hold the list at all, and code in other languages with no long-list test is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits gitea c6e1a45dd; immich e26229809; keycloak a27346ad57; paperless-ngx e35452bee; django 1b823b8f18, 211b631427; rails 795c0f8205, 029d05fb43; SQLite Limits -- read 2026-12-23.

| Database | Most parameters in one statement |
|---|---|
| PostgreSQL, MySQL | 65,535 |
| SQLite | 32,766 by default, 999 before 3.32. Each build can differ |
| SQL Server | 2,100 |
| Oracle | 65,535; 1,000 items in one `IN` list |

```sql
SELECT id FROM item WHERE id = ANY ($1);                        -- PostgreSQL: one array
INSERT INTO item (id, v) SELECT * FROM unnest($1::int[], $2::int[]);
SELECT id FROM item WHERE id IN (SELECT value FROM json_each(?1));   -- SQLite: one JSON text
```

* **An insert multiplies**: 40,000 rows of two columns are 80,000 parameters.
* **Where there is no array, send parts of a fixed size.** Put them in one transaction if they must all happen
  or none. Merge the results yourself: `ORDER BY`, `LIMIT` and `count` hold for one part only.
* **`NOT IN` cannot be cut into parts.** Each part returns what the others exclude. Use a temporary table.
* **Ask first why the program holds the list.** Ids that came from a query belong in a join. paperless-ngx sent
  the id of every document to exclude nothing.
* **Decide what an empty list means** before you build the text.
* **Test with more items than the limit**, on the database you use in production.

Failure-mode check: **how long is this list for the largest customer, and what is the limit here?**

Binding itself is `[R:a-value-is-bound-never-spliced]`.

## Rebuilding a SQLite table with foreign keys on can delete its child rows: switch them off first [R:a-table-rebuild-can-delete-the-children]

> Partly held by pack-test:rust:a_rebuild_keeps_the_children_and_one_that_loses_them_is_undone + pack-test:law:upgraded_equals_new where the controls pack is installed; a migration that another tool runs is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite ALTER TABLE, section 7, Making Other Kinds Of Table Schema Changes; SQLite Foreign Key Support, section 5 -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from SQLite ALTER TABLE and a run on SQLite 3.55.0, 2026-12-23.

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

## A value reaches SQL as a bound parameter, and a name comes from a list in the code [R:a-value-is-bound-never-spliced]

> Partly held by type:E0716 + lint:clippy::disallowed_methods + lint:sql-from-text-py where the controls pack is installed; a name chosen by the user, a condition added piece by piece, and other languages is held by this instruction alone, and without the pack so is the whole rule.

> Written down from OWASP SQL Injection Prevention and Query Parameterization Cheat Sheets -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

```rust
conn.query_row("SELECT name FROM user WHERE id = ?1", [id], ..)      // a value
let col = match sort { Sort::Name => "name", Sort::Joined => "joined_at" };
let sql = format!("SELECT id FROM user ORDER BY {col}, id");         // a name, from the code
```

* **Bind every value**, including numbers, dates and ones from your own database. A stored value was
  somebody's input once.
* **A parameter stands for a value only.** Table names, columns, `ASC` and keywords need a fixed list in
  the code: match the request to it and use the constant, never the request's text.
* **`ORDER BY ?` is the quiet one.** It is legal, and sorts by the same constant for every row.
* **Bind a list one placeholder per item**, or as an array where the database has them. Decide what an
  empty list means before building `IN ()`.
* **`LIKE` with a bound value still reads its `%` and `_`.** Escape them and name the character with
  `ESCAPE` (`[R:search-text-is-escaped-for-like]`).
* **An ORM's raw fragment is a string too.** So is text put together inside a stored procedure.

Failure-mode check: **is any part of this statement's text chosen outside this source file?**

## An `UPDATE` that matched nothing succeeds: check the count, and put the condition in it [R:a-write-checks-how-many-rows-it-changed]

> Partly held by lint:unused_must_use + lint:Relearn_RL09 + pack-test:law:nothing_matched_is_reported where the controls pack is installed; a count that is read and not compared with the number that was meant is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, UPDATE, Outputs -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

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

## In SQLite begin a writing transaction with `BEGIN IMMEDIATE`, and expect to retry [R:a-write-transaction-says-so-at-the-start]

> Partly held by type:E0599 + lint:clippy::disallowed_methods where the controls pack is installed; a mail or a slow call inside the transaction is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite Transaction, DEFERRED and IMMEDIATE; SQLite Result Codes, SQLITE_BUSY_SNAPSHOT; PostgreSQL 19 documentation, Transaction Isolation -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; extended from commits gitea a7d313ab9; immich dc3d6eeec, read 2026-12-23; corrected from a run on PostgreSQL 19.0, 2026-12-23.

* **`BEGIN IMMEDIATE` whenever the transaction may write.** It takes the write lock first, so the timeout
  applies there and the reads are current. In rusqlite, `TransactionBehavior::Immediate`; many drivers
  default to deferred.
* **Set a busy timeout on every connection** (`[R:a-foreign-key-is-checked-only-if-switched-on]` lists
  the others). Without one the first clash is an error.
* **Keep it short.** SQLite has one writer at a time, so a slow transaction is everyone's wait.
* **Do slow work before `BEGIN`**: receive the upload, hash it, store the file. Gitea stored attachments
  inside the transaction, and one slow client held the write lock for everyone.
* **End the transaction when its owner dies.** A backup that failed in immich left `pg_dump` idle in a
  transaction, and its table locks stayed. PostgreSQL ends such a session for you with
  `idle_in_transaction_session_timeout`.
* **A retry repeats the whole transaction**, reads included, from the beginning, a bounded number of times.
  Repeating only the failed statement keeps the old decision.
* **PostgreSQL has the same duty** at Repeatable Read and SERIALIZABLE: SQLSTATE 40001 means run it again.
  So does a deadlock, 40P01.
* **Nothing outside the database happens inside a transaction that may be retried**: no email, no payment.

Failure-mode check: **if this fails with busy or 40001, what runs again, and from where?**

## `sum` over no rows is null, and a grouped query over no rows is no row at all [R:an-aggregate-over-nothing-is-null]

> Partly held by lint:Relearn_RL03 + pack-test:law:answers_with_no_data where the controls pack is installed; `max`, `min` and `avg` in a query with no test is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, Aggregate Functions; SQLite Built-in Aggregate Functions -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

* **`COALESCE(sum(x), 0)`** where zero is the true answer. For `max`, `min` and `avg` there usually is no
  answer, so read the null into an optional type and say so.
* **Null spreads through arithmetic.** `balance - NULL` is null, and a check that compares it passes
  (`[R:a-constraint-admits-null]`).
* **`count` is the only one that gives 0.** `count(*)` counts rows and `count(x)` counts rows where `x` is
  not null.
* **`avg(x)` leaves the nulls out of both halves.** If they mean zero, average `COALESCE(x, 0)`.
* **To report a zero for each day or practice, start from the list of them** and left join the facts
  (`[R:an-outer-join-is-undone-by-where]`).
* **In SQLite `total(x)` gives 0.0**, a float: not for money.

Failure-mode check: **what does this return on the first day, before there is any data?**

## Read the query plan: a function, a wrong leading column or a `LIKE` leaves the index unused [R:an-index-is-used-only-if-the-plan-says-so]

> Partly held by lint:Relearn_RL10 + pack-test:law:no_scan + pack-test:schema:foreign_key_with_no_index_on_the_child where the controls pack is installed; a query whose plan no test pins is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite EXPLAIN QUERY PLAN; SQLite Foreign Key Support, section 3; PostgreSQL 19 documentation, Constraints, Foreign Keys -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, SQLite 3.55.0 and MySQL 9.7.4, and the PostgreSQL 18 release notes, 2026-12-23.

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

## A condition on the right table belongs in `ON`, or the `LEFT JOIN` becomes an inner one [R:an-outer-join-is-undone-by-where]

> Partly held by lint:Relearn_RL02 + lint:Relearn_RL07 + pack-property:law:lonely_parent_appears where the controls pack is installed; a condition with `OR` or with no table name before the column, in a query with no test is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, Table Expressions, Joined Tables; Aggregate Functions, count -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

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

## `NOT IN` over a set holding one null returns no rows: use `NOT EXISTS` [R:not-in-with-a-null-matches-nothing]

> Partly held by lint:Relearn_RL01 + lint:CV05 + pack-property:law:unrelated_row_changes_nothing where the controls pack is installed; `<>` over a column that can be null is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, Subquery Expressions, NOT IN -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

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

## PostgreSQL cannot store the character U+0000 in text: remove it or refuse it where the text arrives [R:postgres-text-refuses-the-nul]

> Partly held by pack-test:law:text_with_a_nul_is_decided where the controls pack is installed; a field that no test sends a zero byte to is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits synapse 0bcae8ad5, f78b68a96, 4325be1a5; mattermost c47f72640; paperless-ngx d2f710222; keycloak df9c635b35; metabase 091c4a68d8; sequelize 7cb7394e; rails 89e6f85413 -- read 2026-12-23.

The character is legal in JSON, in Rust, Java, Python and JavaScript strings, and in UTF-8.

| Stored where | `a`, NUL, `b` |
|---|---|
| PostgreSQL `text` | refused |
| PostgreSQL `jsonb` | refused, 22P05 |
| PostgreSQL `json` | **accepted, and `->>` fails later** |
| PostgreSQL `bytea`, MySQL `text` | stored |
| SQLite `TEXT` | stored, and `length()` says 1 |

* **Decide in one place, where the text enters**, and use a type for the result. Synapse checked each field and
  had missed one.
* **Look at the decoded text, not the JSON.** There it is written `\u0000`, in object keys too.
* **Refuse it in a name or an identifier.** Remove it from a document, a log or an error text, where the rest
  is worth keeping.
* **Clean it before you compare, hash or check for duplicates**, or two different inputs become one.
* **One bad row must not stop a queue.** Store the failure in a form that cannot fail for the same reason.
* **Limit by bytes where the column counts bytes.** Such errors arrive together with texts that are too long.
* **Put a NUL in the test data** of everything that stores a user's text.

Failure-mode check: **what happens to a request whose text holds `\u0000`, and to the next one?**

## `INSERT OR REPLACE` deletes the old row first: use `ON CONFLICT DO UPDATE` [R:replace-is-a-delete]

> Partly held by lint:Relearn_RL04 + pack-property:law:upsert_keeps_the_rest where the controls pack is installed; an upsert that an ORM or a string in the program makes is held by this instruction alone, and without the pack so is the whole rule.

> Written down from SQLite ON CONFLICT clause; SQLite UPSERT -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on MySQL 9.7.4, 2026-12-23.

```sql
INSERT INTO setting (key, value) VALUES (?1, ?2)
ON CONFLICT (key) DO UPDATE SET value = excluded.value;
```

* **Name the conflict target.** Then only that clash is an update, and a clash on any other unique column is
  still an error. `REPLACE` deletes every row it clashes with, so one insert
  can remove several.
* **MySQL's `ON DUPLICATE KEY UPDATE` has no target.** A clash on any unique key updates that row, which may
  not be the one you meant.
* **Delete triggers do not run** for those deletes unless `recursive_triggers` is on, so an audit trigger
  misses them.
* **`INSERT OR IGNORE` hides more than duplicates.** It also skips a row that breaks `NOT NULL` or `CHECK`.
  Write `ON CONFLICT (key) DO NOTHING` when a duplicate is the only thing to ignore.
* **`DO NOTHING ... RETURNING` returns no row on a conflict**, so read the existing one separately.
* **An upsert that must not overwrite newer data** adds
  `WHERE excluded.updated_at > setting.updated_at`.

Failure-mode check: **what happens to the columns and the child rows that this statement does not mention?**

## Transactions that change the same rows take them in the same order, or one is killed [R:rows-are-locked-in-one-order]

> Partly held by lint:Relearn_RL08 + pack-test:law:either_order_commits where the controls pack is installed; single updates in a loop, and two tables taken in two orders is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits mattermost b70f1d859; keycloak 2a95d0abfa; metabase 420f9f0092; discourse dd4650d609; mastodon 1a22eff1e; coolify d9ab3d1e8 -- read 2026-12-23.

```sql
-- session A: rows 1, 2        session B: rows 2, 1        one ends with 40P01
SELECT id FROM item WHERE id = ANY ($1) ORDER BY id FOR UPDATE;   -- first, in both
UPDATE item SET v = v + 1 WHERE id = ANY ($1);
```

* **Sort by the key before the loop**, or lock all the rows with one ordered `SELECT ... FOR UPDATE`. One
  `UPDATE` over many rows promises no order.
* **Order the tables too.** Write down which comes first, for example the parent before the child.
* **Take the strong lock at once.** Two sessions that read with `FOR SHARE` and then update the same row block
  each other (reproduced). Use `FOR UPDATE` for a row you will write. In
  PostgreSQL `FOR NO KEY UPDATE` is enough while the key stays the same. `FOR UPDATE` on a parent also made
  the insert of a child row wait.
* **Touch only the rows that change**, and do what can wait after the commit: counters, statistics, the
  search index. Discourse and Mastodon moved such an update out of the transaction.
* **MySQL also locks the gap where a missing row would be**, at its default level. Look the rows up first and
  delete by primary key, or use Read Committed. SQL that is safe on PostgreSQL can deadlock there.
* **Still run it again.** 40P01, and 1213 in MySQL, mean the whole transaction is gone
  (`[R:a-write-transaction-says-so-at-the-start]`).
* **Test with two sessions and the ids reversed.**

Failure-mode check: **who else writes these rows, and in which order do they reach them?**

A lock outside the database counts as well: paperless-ngx held a file lock and a row lock in two orders.

## Without `ORDER BY` on a unique key, any order and any page can come back [R:rows-have-no-order-unless-asked]

> Partly held by lint:AM09 + lint:Relearn_RL06 + pack-property:law:pages_show_each_row_once + lint:pages-with-no-last-key-py where the controls pack is installed; an order put together by a function, and the first row of a query with no `LIMIT` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PostgreSQL 19 documentation, Sorting Rows, and LIMIT and OFFSET -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, 2026-12-23.

* **End every `ORDER BY` with a unique column**: `ORDER BY created_at DESC, id DESC`. Any `LIMIT`,
  `OFFSET` or "first row" needs it.
* **Page by the last key seen, not by `OFFSET`.** An insert between two pages moves every row, and a large
  offset reads and throws away everything before it.

```sql
SELECT id, created_at FROM event
WHERE (created_at, id) < (?1, ?2)
ORDER BY created_at DESC, id DESC LIMIT 50;
```

* **The page key is `NOT NULL`.** A row whose `created_at` is null compares as unknown and is on no page.
* **An `ORDER BY` in a subquery or a view does not order the outer query.**
* **"The latest row per group" needs a rule for ties**: `row_number() OVER (PARTITION BY g ORDER BY at DESC,
  id DESC)`, then keep 1.
* **Clocks tie and go backwards.** If order matters, store a sequence.
* **In a test, compare sets, or sort first**, unless order is the thing under test.

Failure-mode check: **if two rows tie here, which one comes first, and who decided that?**

## Escape `%`, `_` and the escape character in text that a user searches for [R:search-text-is-escaped-for-like]

> Partly held by lint:Relearn_RL11 + lint:like-from-text-py + pack-property:law:search_text_is_no_pattern where the controls pack is installed; a pattern that a query builder makes is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits discourse 20c48bef71, 2a7085d05a; zitadel 8bc56f6fe; strapi 5515b29fed; mastodon 8152584cf; metabase 90b3db6dec; hibernate-orm e17cdef9c4 -- read 2026-12-23.

Binding stops the text from being SQL. It is still a pattern.

```sql
SELECT n FROM f WHERE n LIKE 'report_1.pdf';                  -- report_1.pdf and reportX1.pdf
SELECT n FROM f WHERE n LIKE 'report\_1.pdf' ESCAPE '\';      -- report_1.pdf
SELECT n FROM f WHERE n LIKE '%' || '%' || '%';               -- every row
```

* **Escape the escape character first**, then `%` and `_`. In the other order you escape your own.
* **Write `ESCAPE` each time.** PostgreSQL has a backslash by default. SQLite has none, and there the
  escaped text matched nothing.
* **Use `!` as the escape character if the query must run on MySQL too.** There a backslash also escapes the
  quote, so `ESCAPE '\'` does not parse. `!` ran on SQLite and PostgreSQL. MySQL was not run.
* **If you want no pattern, use none**: `=`, or `instr(n, ?1) > 0` in SQLite and `strpos` in PostgreSQL. Both
  tell capitals from small letters, and SQLite's `LIKE` does not.
* **Never use `LIKE` for a decision about access.** A user named `_` matches every name of one letter.
* **Put it in one function** that takes the text and returns the pattern. An ORM's `contains` may do it or
  not, so test it with `_`.
* **Refuse a very short search on a large table.** A pattern that begins with `%` cannot use an ordinary
  index.

Failure-mode check: **what does this search return for a single `_`?**

The binding is `[R:a-value-is-bound-never-spliced]`.

<!-- relearn:generated v0.8.0 sha256=9a82b6459a9aa8756f6575067191ecdca761b4e5d303163c23e281410c75db53 rules=R:a-column-type-is-a-hint-unless-strict,R:a-constraint-admits-null,R:a-foreign-key-is-checked-only-if-switched-on,R:a-join-multiplies-before-it-sums,R:a-long-name-is-cut-without-an-error,R:a-migration-is-tested-on-old-data,R:a-migration-runs-whole-or-not-at-all,R:a-read-then-write-is-one-transaction,R:a-schema-change-takes-a-lock,R:a-statement-has-a-limit-on-its-parameters,R:a-table-rebuild-can-delete-the-children,R:a-value-is-bound-never-spliced,R:a-write-checks-how-many-rows-it-changed,R:a-write-transaction-says-so-at-the-start,R:an-aggregate-over-nothing-is-null,R:an-index-is-used-only-if-the-plan-says-so,R:an-outer-join-is-undone-by-where,R:not-in-with-a-null-matches-nothing,R:postgres-text-refuses-the-nul,R:replace-is-a-delete,R:rows-are-locked-in-one-order,R:rows-have-no-order-unless-asked,R:search-text-is-escaped-for-like -- DO NOT EDIT; regenerate with `relearn build` -->
