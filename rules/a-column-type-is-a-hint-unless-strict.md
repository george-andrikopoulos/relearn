+++
tag = "R:a-column-type-is-a-hint-unless-strict"
title = "In SQLite a column's type is a hint: create every table `STRICT`"
error_class = "Declaring `INTEGER` in SQLite and assuming a number comes back, when an ordinary table stores the text `abc` there -- and writing a string in double quotes, which is a column name if one exists and a string if it does not, so a misspelt column compares with its own name"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite STRICT Tables; SQLite Quirks, Double-quoted String Literals Are Accepted -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "partial", by = "lint:clippy::disallowed_methods + pack-test:schema:not_strict", uncovered = "dates, booleans and decimals kept as `TEXT` or `INTEGER`, which each reader has to parse", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite 3.45.1: `abc` went into an INTEGER column and came back as text, a STRICT table refused it, and selecting nosuch in double quotes returned the word nosuch."
+++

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
