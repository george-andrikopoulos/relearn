-- finds: null passes the unique, null may pass a check
CREATE TABLE t (id INTEGER PRIMARY KEY, u INTEGER, d TEXT, amount INTEGER CHECK (amount > 0), UNIQUE (u, d)) STRICT;
