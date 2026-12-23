import contextlib
import socket
import sqlite3
import tempfile
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path
from types import TracebackType
from typing import Self


def dial() -> socket.socket:
    return socket.create_connection(("x", 1))


with Path("x").open(encoding="utf-8") as f, tempfile.TemporaryDirectory() as t, dial() as s:
    print(f.read(), t, s)
with contextlib.closing(sqlite3.connect("db")) as db:
    print(db)
with contextlib.ExitStack() as stack:
    files = [stack.enter_context(p.open(encoding="utf-8")) for p in Path().iterdir()]


class Client:
    def __init__(self) -> None:
        self.sock = socket.socket()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, a: type[BaseException] | None, b: BaseException | None, c: TracebackType | None) -> None:
        self.sock.close()


@contextmanager
def session() -> Generator[int]:
    try:
        yield 1
    finally:
        print("close")
