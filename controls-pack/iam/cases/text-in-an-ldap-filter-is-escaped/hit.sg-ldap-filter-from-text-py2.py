def by_name(field, user):
    return f"({field}={user})"


def by_key(key, uid):
    return "(%s=%s)" % (key, uid)
