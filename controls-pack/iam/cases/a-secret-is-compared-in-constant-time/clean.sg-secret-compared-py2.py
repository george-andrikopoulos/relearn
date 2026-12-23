import hmac


def check(body, users):
    return hmac.compare_digest(users[body.name].password.encode(), body.password.encode())


def query(table, token_hash):
    return table.c.token_hash == token_hash
