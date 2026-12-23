import sqlite3

import db_laws as laws


def case(_):
    c = sqlite3.connect(":memory:")
    c.execute("CREATE TABLE event (id INTEGER PRIMARY KEY, at INTEGER NOT NULL) STRICT")
    c.execute("INSERT INTO event VALUES (1, 5), (2, 5), (3, 5), (4, 5), (5, 4), (6, 4), (7, 4)")

    def page(cursor):
        got = [r[0] for r in c.execute("SELECT id FROM event ORDER BY at DESC LIMIT 3 OFFSET ?", (cursor or 0,))]
        return got, (cursor or 0) + 3 if got else None

    laws.pages_show_each_row_once(page, range(1, 8), lambda: c.execute("INSERT INTO event (at) VALUES (50)"))
