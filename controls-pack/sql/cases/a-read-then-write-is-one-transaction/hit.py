import db_laws as laws


def table(pg):
    with pg() as c:
        c.execute("DROP TABLE IF EXISTS t")
        c.execute("CREATE TABLE t (id int PRIMARY KEY, v int NOT NULL)")
        c.execute("INSERT INTO t VALUES (1, 100), (2, 100)")


def left(c):
    with c.transaction():
        return c.execute("SELECT v FROM t WHERE id = 1").fetchone()[0]


def take(c):
    with c.transaction():  # Read Committed: the check is stale by the write
        v = c.execute("SELECT v FROM t WHERE id = 1").fetchone()[0]
        if v < 30:
            return 0
        c.execute("UPDATE t SET v = %s WHERE id = 1", (v - 30,))
        return 30


def case(pg):
    table(pg)
    laws.two_at_once_add_up(pg, take, left)
