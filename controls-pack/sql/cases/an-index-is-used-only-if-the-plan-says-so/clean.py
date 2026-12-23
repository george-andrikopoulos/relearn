import sqlite3

import db_laws as laws


def case(_):
    c = sqlite3.connect(":memory:")
    c.execute("CREATE TABLE event (id INTEGER PRIMARY KEY, at TEXT NOT NULL, body TEXT) STRICT")
    c.execute("CREATE INDEX event_at ON event (at)")
    laws.no_scan(c, "SELECT id FROM event WHERE at >= '2026-01-01' AND at < '2026-01-02'")
