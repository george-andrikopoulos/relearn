+++
tag = "R:search-text-is-escaped-for-like"
title = "Escape `%`, `_` and the escape character in text that a user searches for"
error_class = "Binding a user's text into a `LIKE` pattern as it is, so `_` and `%` in it match other rows"
home = { kind = "domain", name = "sql" }
created = "2026-12-23"
origin = "codified"
source = "Commits discourse 20c48bef71, 2a7085d05a; zitadel 8bc56f6fe; strapi 5515b29fed; mastodon 8152584cf; metabase 90b3db6dec; hibernate-orm e17cdef9c4 -- read 2026-12-23"
status = { kind = "partial", by = "lint:Relearn_RL11 + lint:like-from-text-py + pack-property:law:search_text_is_no_pattern", uncovered = "a pattern that a query builder makes", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Six projects had fixed it. In one of them it disclosed data. The examples ran on SQLite 3.50.4 and PostgreSQL 18.7."
+++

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
