-- finds: null passes the unique, null passes the check
CREATE TABLE t (id int PRIMARY KEY, u int, d date, amount int CHECK (amount > 0));
CREATE UNIQUE INDEX one_live ON t (u, d);
