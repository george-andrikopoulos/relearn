import traceback

errors: list[str] = []


def ask(nodes: list[int]) -> None:
    error: Exception | None = None
    try:
        for node in nodes:
            try:
                print(node)
                error = None
                break
            except OSError as e:
                error = e
                errors.extend(traceback.format_exception(e))
        if error is not None:
            raise error
    finally:
        del error


def find() -> None:
    raise KeyError("not found")


def handed_on(reply: Exception) -> None:
    try:
        raise reply
    finally:
        del reply


def fresh(name: str) -> None:
    missing = KeyError(name)
    raise missing
