CREATE TABLE t (id int PRIMARY KEY, u int NOT NULL, d date, amount int NOT NULL CHECK (amount > 0), z int UNIQUE NULLS NOT DISTINCT);
CREATE UNIQUE INDEX one_live ON t (u) WHERE d IS NULL;
