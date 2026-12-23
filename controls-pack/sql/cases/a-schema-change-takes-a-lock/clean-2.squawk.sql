-- squawk-ignore-file require-lock-timeout, require-statement-timeout, prefer-robust-stmts
-- lock_timeout would leave an invalid index, and IF NOT EXISTS would then accept it.
SET lock_timeout = 0;
SET statement_timeout = 0;
DROP INDEX CONCURRENTLY IF EXISTS i;
CREATE INDEX CONCURRENTLY i ON t (a);
