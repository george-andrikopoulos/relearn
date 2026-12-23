+++
tag = "R:a-value-is-bound-never-spliced"
title = "A value reaches SQL as a bound parameter, and a name comes from a list in the code"
error_class = "Building a statement by formatting a value into its text, so a quote breaks it and a chosen value rewrites it -- or trying to bind a table name or a sort column, which either fails or silently sorts by a constant"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "OWASP SQL Injection Prevention and Query Parameterization Cheat Sheets -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21"
status = { kind = "partial", by = "type:E0716 + lint:clippy::disallowed_methods + lint:sql-from-text-py", uncovered = "a name chosen by the user, a condition added piece by piece, and other languages", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced: `1 or 1=1` spliced after `where id=` returned every row and bound returned none. `ORDER BY ?` bound to a column name was accepted and did not sort by that column."
+++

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
