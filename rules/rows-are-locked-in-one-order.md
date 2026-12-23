+++
tag = "R:rows-are-locked-in-one-order"
title = "Transactions that change the same rows take them in the same order, or one is killed"
error_class = "Updating rows in the order a map, a request or a user gave them, or reading a row with a shared lock and then writing it, so that two transactions each hold what the other needs and the database ends one of them"
home = { kind = "domain", name = "sql" }
created = "2026-12-23"
origin = "codified"
source = "Commits mattermost b70f1d859; keycloak 2a95d0abfa; metabase 420f9f0092; discourse dd4650d609; mastodon 1a22eff1e; coolify d9ab3d1e8 -- read 2026-12-23"
status = { kind = "partial", by = "lint:Relearn_RL08 + pack-test:law:either_order_commits", uncovered = "single updates in a loop, and two tables taken in two orders", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six projects had fixed a deadlock. In three the cause was the order, or a lock made stronger later: mattermost, keycloak and coolify. Reproduced on PostgreSQL 19.0: rows 1, 2 against 2, 1 ended with SQLSTATE 40P01, and both in the order 1, 2 committed. On MySQL 9.7.4 two sessions that deleted a missing row and then inserted it ended with error 1213."
+++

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
