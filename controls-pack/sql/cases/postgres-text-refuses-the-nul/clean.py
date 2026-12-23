import db_laws as laws


def case(pg):
    with pg() as c:
        c.execute("CREATE TABLE IF NOT EXISTS note (body text)")

        def store(s):
            with c.transaction():
                c.execute("INSERT INTO note VALUES (%s)", (s.replace("\0", ""),))

        laws.text_with_a_nul_is_decided(store, ValueError)
