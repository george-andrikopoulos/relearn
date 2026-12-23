-- finds: constraint not validated or not enforced
CREATE TABLE p (id int PRIMARY KEY);
CREATE TABLE c (id int PRIMARY KEY, p int NOT NULL REFERENCES p NOT ENFORCED);
CREATE INDEX c_p ON c (p);
