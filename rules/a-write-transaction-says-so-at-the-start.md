+++
tag = "R:a-write-transaction-says-so-at-the-start"
title = "In SQLite begin a writing transaction with `BEGIN IMMEDIATE`, and expect to retry"
error_class = "Opening a transaction with a plain `BEGIN`, reading, then writing -- which fails at once with `database is locked` if another connection wrote in between, whatever the busy timeout, because the read is already stale"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite Transaction, DEFERRED and IMMEDIATE; SQLite Result Codes, SQLITE_BUSY_SNAPSHOT; PostgreSQL 19 documentation, Transaction Isolation -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; extended from commits gitea a7d313ab9; immich dc3d6eeec, read 2026-12-23; corrected from a run on PostgreSQL 19.0, 2026-12-23"
status = { kind = "partial", by = "type:E0599 + lint:clippy::disallowed_methods", uncovered = "a mail or a slow call inside the transaction", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite 3.45.1 in WAL mode: with a 2 s busy timeout the late write failed in 0.00 s, while a second `BEGIN IMMEDIATE` waited 0.5 s for the first to commit and then succeeded."
+++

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
