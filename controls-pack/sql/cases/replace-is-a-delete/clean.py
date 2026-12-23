import sqlite3

import db_laws as laws


def case(_):
    c = sqlite3.connect(":memory:")
    c.execute("CREATE TABLE setting (k TEXT PRIMARY KEY NOT NULL, v INTEGER, note TEXT DEFAULT 'none') STRICT")
    c.execute("INSERT INTO setting VALUES ('a', 1, 'kept')")
    laws.upsert_keeps_the_rest(c, lambda: c.execute("INSERT INTO setting (k, v) VALUES ('a', 2) ON CONFLICT (k) DO UPDATE SET v = excluded.v"), "SELECT note FROM setting")
