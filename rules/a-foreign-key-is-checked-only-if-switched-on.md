+++
tag = "R:a-foreign-key-is-checked-only-if-switched-on"
title = "SQLite ignores foreign keys unless each connection switches them on"
error_class = "Declaring `REFERENCES` in SQLite and assuming it is enforced, when enforcement is off by default and per connection -- so a second tool, a test helper or a migration script writes orphans -- or running the pragma inside a transaction, where it does nothing and reports nothing"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite Foreign Key Support, sections 2 and 3 -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods + pack-test:schema:orphan", uncovered = "another program that opens the same file", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite 3.45.1: `PRAGMA foreign_keys` read 0 on a new connection, a child of parent 99 was accepted with no such parent, and the pragma sent inside a transaction left the setting unchanged."
+++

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
