import sys

NOT_FOUND = KeyError("not found")
errors: list[Exception] = []


class Pool:
    def __init__(self) -> None:
        self.last: Exception | None = None

    def ask(self) -> None:
        try:
            print()
        except OSError as e:
            self.last = e  # HIT typed:exception-kept


def ask(nodes: list[int]) -> None:
    error: Exception | None = None
    for node in nodes:
        try:
            print(node)
        except OSError as e:
            error = e  # HIT typed:exception-kept
            errors.append(e)  # HIT typed:exception-kept
            print(sys.exc_info())  # HIT ruff:TID251
    if error is not None:
        raise error


def find() -> None:
    raise NOT_FOUND  # HIT typed:shared-exception-raised


def remember(e: Exception) -> None:
    errors.append(e)  # MISSED a function that the handler passes it to


def later() -> None:
    try:
        print()
    except OSError as e:
        remember(e)  # MISSED


def result(reply: Exception) -> None:
    raise reply  # HIT typed:raised-from-a-local
