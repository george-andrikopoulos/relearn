+++
tag = "R:a-long-name-is-cut-without-an-error"
title = "Keep generated names inside the database's limit, and keep them different"
error_class = "Building an index, constraint or alias name from table and column names without checking its length, so the database refuses it, or cuts it and two names become one"
home = { kind = "domain", name = "sql" }
created = "2026-12-23"
origin = "codified"
source = "Commits gorm 26663ab; mikro-orm 1987833d, 5b866fab; rails 3682aa1016; dbt-core c3b5b88cd; prisma 71b946c49; django 6bdc3c58b6, a5c49174b9; alembic bd07706; typeorm b55a417e, for Oracle's limit; sequelize 5c3b4e3b, for a savepoint -- read 2026-12-23"
status = { kind = "partial", by = "lint:Relearn_RL12", uncovered = "a name that a program or an ORM puts together", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four projects had fixed it: gorm, mikro-orm, rails and dbt-core. prisma's warning had counted characters where PostgreSQL counts bytes. django and alembic had compared the catalog with the uncut name, and typeorm and sequelize had met a database that refuses the name. The example ran on PostgreSQL 18.7. MySQL and Oracle were not run: their refusal is from the commits of mikro-orm and trino 5e520fcea3."
+++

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
