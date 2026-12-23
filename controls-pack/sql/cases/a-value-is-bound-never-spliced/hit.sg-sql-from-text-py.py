def tables(cur, schema):
    cur.execute(f"SELECT table_name FROM information_schema.tables WHERE table_schema = '{schema}'")
