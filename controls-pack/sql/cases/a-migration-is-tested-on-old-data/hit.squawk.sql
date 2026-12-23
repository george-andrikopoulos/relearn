-- expect: adding-required-field
SET lock_timeout = '3s';
SET statement_timeout = '60s';
ALTER TABLE t ADD COLUMN IF NOT EXISTS c bigint NOT NULL;
