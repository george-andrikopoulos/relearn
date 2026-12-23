import sqlite3

import db_laws as laws


def case(_):
    c = sqlite3.connect(":memory:")
    c.execute("CREATE TABLE t (id INTEGER PRIMARY KEY, v INTEGER) STRICT")

    def book(id_):
        c.execute("UPDATE t SET v = 1 WHERE id = ?", (id_,))

    laws.nothing_matched_is_reported(lambda: book(7))
