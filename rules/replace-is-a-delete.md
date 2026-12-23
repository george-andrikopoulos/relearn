+++
tag = "R:replace-is-a-delete"
title = "`INSERT OR REPLACE` deletes the old row first: use `ON CONFLICT DO UPDATE`"
error_class = "Using SQLite's `INSERT OR REPLACE`, or MySQL's `REPLACE`, as an upsert -- it deletes the existing row and inserts a new one, so every column not named goes back to its default and `ON DELETE CASCADE` removes the children"
home = { kind = "domain", name = "sql" }
created = "2026-12-21"
origin = "codified"
source = "SQLite ON CONFLICT clause; SQLite UPSERT -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on MySQL 9.7.4, 2026-12-23"
status = { kind = "partial", by = "lint:Relearn_RL04 + pack-property:law:upsert_keeps_the_rest", uncovered = "an upsert that an ORM or a string in the program makes", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the SQL set. Reproduced on SQLite: replacing a parent row that had a note and one child left the note null and no child. `ON CONFLICT DO UPDATE` kept both."
+++

```sql
INSERT INTO setting (key, value) VALUES (?1, ?2)
ON CONFLICT (key) DO UPDATE SET value = excluded.value;
```

* **Name the conflict target.** Then only that clash is an update, and a clash on any other unique column is
  still an error. `REPLACE` deletes every row it clashes with, so one insert
  can remove several.
* **MySQL's `ON DUPLICATE KEY UPDATE` has no target.** A clash on any unique key updates that row, which may
  not be the one you meant.
* **Delete triggers do not run** for those deletes unless `recursive_triggers` is on, so an audit trigger
  misses them.
* **`INSERT OR IGNORE` hides more than duplicates.** It also skips a row that breaks `NOT NULL` or `CHECK`.
  Write `ON CONFLICT (key) DO NOTHING` when a duplicate is the only thing to ignore.
* **`DO NOTHING ... RETURNING` returns no row on a conflict**, so read the existing one separately.
* **An upsert that must not overwrite newer data** adds
  `WHERE excluded.updated_at > setting.updated_at`.

Failure-mode check: **what happens to the columns and the child rows that this statement does not mention?**
