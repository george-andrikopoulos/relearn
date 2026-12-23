+++
tag = "R:a-read-then-write-is-one-transaction"
title = "A decision and the write it leads to belong in one transaction, or in one statement"
error_class = "Reading a balance, a stock count or a free slot, deciding in the program and writing the result back -- so two requests read the same value and the second overwrites the first -- or wrapping them in a transaction at the default isolation level, which does not prevent it"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "PostgreSQL 19 documentation, Transaction Isolation -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23"
status = { kind = "partial", by = "pack-property:law:two_at_once_add_up", uncovered = "decisions that no test makes two callers take at once", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: two connections read 100, one took 30 and the other 50, and the balance ended at 50 where 20 was right. No error was raised."
+++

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
