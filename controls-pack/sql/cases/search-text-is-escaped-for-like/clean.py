import db_laws as laws


def case(pg):
    c = pg()
    c.execute("CREATE TEMP TABLE f (n text)")
    for n in ("report_1", "reportX1", "50%", "500", "a!b", "a\\b"):
        c.execute("INSERT INTO f VALUES (%s)", (n,))
    def pattern(t):
        return "%" + t.replace("!", "!!").replace("%", "!%").replace("_", "!_") + "%"

    laws.search_text_is_no_pattern(lambda t: [r[0] for r in c.execute("SELECT n FROM f WHERE n ILIKE %s ESCAPE '!'", (pattern(t),))])
