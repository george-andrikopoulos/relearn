BEGIN;
SET LOCAL lock_timeout = '3s';
SET LOCAL statement_timeout = '60s';
ALTER TABLE t ADD CONSTRAINT k CHECK (a > 0) NOT VALID;
COMMIT;
