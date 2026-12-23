import json
import sqlite3

import db_laws as laws


def case(_):
    c = sqlite3.connect(":memory:")
    c.setlimit(sqlite3.SQLITE_LIMIT_VARIABLE_NUMBER, 32766)  # the default of SQLite; some builds allow more
    c.execute("CREATE TABLE t (id INTEGER PRIMARY KEY) STRICT")

    def find(ids):
        return c.execute("SELECT id FROM t WHERE id IN (SELECT value FROM json_each(?))", (json.dumps(ids),)).fetchall()

    laws.takes_a_long_list(find)
    json.dumps([])
