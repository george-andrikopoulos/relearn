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
    with c.transaction():
        return 30 * c.execute("UPDATE t SET v = v - 30 WHERE id = 1 AND v >= 30").rowcount


def case(pg):
    table(pg)
    laws.two_at_once_add_up(pg, take, left)
