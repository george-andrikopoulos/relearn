import sqlite3

import db_laws as laws


def case(_):
    c = sqlite3.connect(":memory:")
    c.execute("CREATE TABLE event (id INTEGER PRIMARY KEY, at INTEGER NOT NULL) STRICT")
    c.execute("INSERT INTO event VALUES (1, 5), (2, 5), (3, 5), (4, 5), (5, 4), (6, 4), (7, 4)")

    def page(cursor):
        got = c.execute("SELECT at, id FROM event WHERE (at, id) < (?, ?) ORDER BY at DESC, id DESC LIMIT 3", cursor or (99, 0)).fetchall()
        return [r[1] for r in got], got[-1] if got else None

    laws.pages_show_each_row_once(page, range(1, 8), lambda: c.execute("INSERT INTO event (at) VALUES (50)"))
