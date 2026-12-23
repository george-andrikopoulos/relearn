import db_laws as laws


def table(pg):
    with pg() as c:
        c.execute("DROP TABLE IF EXISTS t")
        c.execute("CREATE TABLE t (id int PRIMARY KEY, v int NOT NULL)")
        c.execute("INSERT INTO t VALUES (1, 100), (2, 100)")


def left(c):
    with c.transaction():
        return c.execute("SELECT v FROM t WHERE id = 1").fetchone()[0]


def work(c, ids):
    with c.transaction():
        for i in sorted(ids):
            c.execute("UPDATE t SET v = v + 1 WHERE id = %s", (i,))


def case(pg):
    table(pg)
    laws.either_order_commits(pg, work, [1, 2])
