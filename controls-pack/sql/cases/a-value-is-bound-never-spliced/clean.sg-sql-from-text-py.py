def tables(cur, schema):
    cur.execute("SELECT table_name FROM information_schema.tables WHERE table_schema = %s", (schema,))


def count(cur, table):
    cur.execute(f"SELECT count(*) FROM {KNOWN[table]}")
