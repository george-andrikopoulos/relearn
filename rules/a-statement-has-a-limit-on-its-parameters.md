+++
tag = "R:a-statement-has-a-limit-on-its-parameters"
title = "A list bound one parameter per item has a limit: send an array, or send it in parts"
error_class = "Building `IN (?, ?, ...)` or a many-row `INSERT` with one parameter for each item of a list that grows with the data, which works in every test and fails on the first customer with 70,000 rows"
home = { kind = "domain", name = "sql" }
created = "2026-12-23"
origin = "codified"
source = "Commits gitea c6e1a45dd; immich e26229809; keycloak a27346ad57; paperless-ngx e35452bee; django 1b823b8f18, 211b631427; rails 795c0f8205, 029d05fb43; SQLite Limits -- read 2026-12-23"
status = { kind = "partial", by = "type:E0716 + pack-test:law:takes_a_long_list", uncovered = "whether the program should hold the list at all, and code in other languages with no long-list test", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six projects had fixed it. Reproduced on PostgreSQL 19.0: 65,535 parameters were accepted and 65,536 refused, while one array of 70,000 was one parameter."
+++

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
