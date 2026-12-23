-- Run on a database that the program's own migrations made. Every row printed is a finding.
-- R:a-constraint-admits-null, R:an-index-is-used-only-if-the-plan-says-so,
-- R:a-foreign-key-is-checked-only-if-switched-on, R:a-migration-runs-whole-or-not-at-all,
-- R:postgres-text-refuses-the-nul
WITH mine AS (
    SELECT c.oid FROM pg_class AS c JOIN pg_namespace AS n ON n.oid = c.relnamespace
     WHERE c.relkind IN ('r', 'p') AND n.nspname NOT LIKE 'pg\_%' AND n.nspname <> 'information_schema'
)
SELECT 'invalid index' AS finding, indexrelid::regclass::text AS place FROM pg_index WHERE NOT indisvalid
UNION ALL
SELECT 'constraint not validated or not enforced', conrelid::regclass || '.' || conname
  FROM pg_constraint WHERE conrelid IN (SELECT oid FROM mine) AND NOT (convalidated AND conenforced)
UNION ALL
SELECT 'null passes the check', c.conrelid::regclass || '.' || a.attname
  FROM pg_constraint AS c JOIN pg_attribute AS a ON a.attrelid = c.conrelid AND a.attnum = ANY (c.conkey)
 WHERE c.conrelid IN (SELECT oid FROM mine) AND c.contype = 'c' AND NOT a.attnotnull
   AND pg_get_constraintdef(c.oid) !~* 'is (not )?null'
UNION ALL
-- every unique index, made by a constraint or not; one with a WHERE has said which rows it means
SELECT 'null passes the unique', i.indexrelid::regclass || '.' || a.attname
  FROM pg_index AS i JOIN pg_attribute AS a ON a.attrelid = i.indrelid AND a.attnum = ANY (i.indkey)
 WHERE i.indrelid IN (SELECT oid FROM mine) AND i.indisunique AND i.indpred IS NULL
   AND NOT i.indnullsnotdistinct AND NOT a.attnotnull
UNION ALL
SELECT 'foreign key with no index on the child', c.conrelid::regclass || '.' || c.conname
  FROM pg_constraint AS c
 WHERE c.conrelid IN (SELECT oid FROM mine) AND c.contype = 'f' AND NOT EXISTS (
       SELECT 1 FROM pg_index AS i
        WHERE i.indrelid = c.conrelid AND i.indpred IS NULL
          AND (i.indkey::int2[])[0:cardinality(c.conkey) - 1] @> c.conkey)
UNION ALL
SELECT 'json, not jsonb', attrelid::regclass || '.' || attname
  FROM pg_attribute WHERE atttypid = 'json'::regtype AND attnum > 0 AND attrelid IN (SELECT oid FROM mine)
ORDER BY 1, 2;
