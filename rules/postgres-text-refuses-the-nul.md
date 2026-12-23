+++
tag = "R:postgres-text-refuses-the-nul"
title = "PostgreSQL cannot store the character U+0000 in text: remove it or refuse it where the text arrives"
error_class = "Accepting any valid string from a web request, a document or a mail and storing it, when PostgreSQL refuses a NUL in `text` and `jsonb`, so one strange input fails the request, or the whole batch, again and again"
home = { kind = "domain", name = "sql" }
created = "2026-12-23"
origin = "codified"
source = "Commits synapse 0bcae8ad5, f78b68a96, 4325be1a5; mattermost c47f72640; paperless-ngx d2f710222; keycloak df9c635b35; metabase 091c4a68d8; sequelize 7cb7394e; rails 89e6f85413 -- read 2026-12-23"
status = { kind = "partial", by = "pack-test:law:text_with_a_nul_is_decided", uncovered = "a field that no test sends a zero byte to", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six projects had fixed it, and Rails had given the error a name. In keycloak one stored error message with a NUL rolled back the batch it was in, and every later run failed at the same row. The results were printed by PostgreSQL 19.0, MySQL 9.7.4 and SQLite 3.55.0."
+++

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
