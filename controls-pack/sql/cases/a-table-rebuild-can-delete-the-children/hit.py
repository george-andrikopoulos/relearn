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
    for s in ("CREATE TABLE n (id INTEGER PRIMARY KEY, name TEXT UNIQUE) STRICT", "INSERT INTO n (id, name) SELECT id, name FROM p",
              "DROP TABLE p", "ALTER TABLE n RENAME TO p", "PRAGMA user_version = 2"):
        c.execute(s)


def case(_):
    old = version_1(["INSERT INTO p VALUES (1, 'a')", "INSERT INTO c VALUES (1, 1)"])
    laws.upgraded_equals_new(old, version_1(), migrate, laws.sqlite_schema, ["SELECT * FROM c", "SELECT id FROM p"])
