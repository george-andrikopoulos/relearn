-- Run on a database that the program's own migrations made. Every row printed is a finding.
-- R:a-column-type-is-a-hint-unless-strict, R:a-constraint-admits-null,
-- R:an-index-is-used-only-if-the-plan-says-so, R:a-foreign-key-is-checked-only-if-switched-on
SELECT 'not strict' AS finding, name AS place FROM pragma_table_list
 WHERE schema = 'main' AND type = 'table' AND strict = 0 AND name NOT LIKE 'sqlite_%'
UNION ALL
SELECT 'null passes the unique', m.name || '.' || c.name
  FROM sqlite_schema AS m, pragma_table_info(m.name) AS c
 WHERE m.type = 'table' AND c."notnull" = 0
   AND NOT (c.pk > 0 AND upper(c.type) = 'INTEGER')            -- the rowid itself
   AND c.name IN (SELECT ii.name FROM pragma_index_list(m.name) AS il, pragma_index_info(il.name) AS ii
                   WHERE il."unique" = 1 AND il.partial = 0)
UNION ALL
-- SQLite lists no checks, so the text is read: a nullable column, in a table with a CHECK that names it
SELECT 'null may pass a check', m.name || '.' || c.name
  FROM sqlite_schema AS m, pragma_table_info(m.name) AS c
 WHERE m.type = 'table' AND c."notnull" = 0 AND NOT (c.pk > 0 AND upper(c.type) = 'INTEGER')
   AND replace(replace(upper(m.sql), ' ', ''), '"', '') GLOB '*CHECK([^)]*' || upper(c.name) || '*'
   AND upper(m.sql) NOT GLOB '*' || upper(c.name) || ' IS N*'
UNION ALL
SELECT 'foreign key with no index on the child', m.name || '.' || f."from"
  FROM sqlite_schema AS m, pragma_foreign_key_list(m.name) AS f
 WHERE m.type = 'table' AND f.seq = 0
   AND NOT EXISTS (SELECT 1 FROM pragma_index_list(m.name) AS il, pragma_index_info(il.name) AS ii
                    WHERE ii.seqno = 0 AND ii.name = f."from")
   AND NOT EXISTS (SELECT 1 FROM pragma_table_info(m.name) AS c WHERE c.pk = 1 AND c.name = f."from")
UNION ALL
SELECT 'orphan', "table" || ' rowid ' || rowid FROM pragma_foreign_key_check
ORDER BY 1, 2;
