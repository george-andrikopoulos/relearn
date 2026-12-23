def by_name(field, user):
    return f"({field}={escape_filter_chars(user)})"


def log(host, port):
    return f"pool(host={host}, port={port})"
