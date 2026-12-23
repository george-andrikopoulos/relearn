-- expect: require-lock-timeout require-concurrent-index-creation constraint-missing-not-valid changing-column-type adding-field-with-default adding-foreign-key-constraint adding-not-nullable-field
ALTER TABLE t ADD CONSTRAINT k CHECK (a > 0);
CREATE INDEX i ON t (a);
ALTER TABLE t ALTER COLUMN a TYPE bigint;
ALTER TABLE t ADD COLUMN u uuid DEFAULT gen_random_uuid();
ALTER TABLE t ALTER COLUMN a SET NOT NULL;
ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (p) REFERENCES par (id);
