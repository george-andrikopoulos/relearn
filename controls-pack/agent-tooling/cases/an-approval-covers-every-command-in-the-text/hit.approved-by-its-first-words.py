# want: approved-by-its-first-words
def is_allowed(command, allowed):
    return any(command.startswith(a) for a in allowed)
