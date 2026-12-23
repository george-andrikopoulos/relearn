import sqlite3

import db_laws as laws

V1 = ("CREATE TABLE p (id INTEGER PRIMARY KEY, name TEXT) STRICT",
      "CREATE TABLE c (id INTEGER PRIMARY KEY, p INTEGER NOT NULL REFERENCES p (id) ON DELETE CASCADE) STRICT",
      "PRAGMA user_version = 1")


def version_1(data=()):
    c = sqlite3.connect(":memory:", isolation_level=None)
    c.execute("PRAGMA foreign_keys = ON")
    for s in (*V1, *data):
        c.execute(s)
    return c


def migrate(c):
    c.execute("UPDATE p SET name = name || ' ' || id WHERE id NOT IN (SELECT min(id) FROM p GROUP BY name)")
    c.execute("CREATE UNIQUE INDEX p_name ON p (name)")
    c.execute("PRAGMA user_version = 2")


def case(_):
    old = version_1(["INSERT INTO p VALUES (1, 'a'), (2, 'a')"])
    laws.upgraded_equals_new(old, version_1(), migrate, laws.sqlite_schema, ["SELECT id FROM p"])
