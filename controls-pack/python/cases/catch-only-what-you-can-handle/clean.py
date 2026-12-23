import contextlib
import logging


class Failed(Exception): ...


def a() -> None:
    with contextlib.suppress(FileNotFoundError):
        print()
    try:
        print()
    except ValueError as e:
        raise Failed("w") from e


def serve() -> None:
    try:
        a()
    except Exception:
        logging.getLogger(__name__).exception("request failed")
