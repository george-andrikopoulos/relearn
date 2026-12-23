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
    c.execute("BEGIN IMMEDIATE")
    for s in ("CREATE TABLE a (x TEXT) STRICT", "CREATE TABLE b (x TEXT) STRICT", "PRAGMA user_version = 2"):
        c.execute(s)
    c.execute("COMMIT")


def case(_):
    laws.every_fault_can_be_repeated(version_1, migrate, laws.sqlite_schema)
