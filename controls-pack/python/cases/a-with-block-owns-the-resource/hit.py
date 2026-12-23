import socket
import sqlite3
import tempfile
import threading
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path

f = open("x", encoding="utf-8")  # HIT ruff:SIM115 typed:resource-without-with
data = Path("x").open(encoding="utf-8").read()  # HIT typed:resource-without-with
s = socket.socket()  # HIT typed:resource-without-with
t = tempfile.TemporaryDirectory()  # HIT typed:resource-without-with
lock = threading.Lock()  # HIT ruff:TID251
lock.acquire()  # HIT typed:acquired-outside-with
with sqlite3.connect("db") as db:  # HIT typed:with-does-not-close
    print(db)


def dial() -> socket.socket:
    return socket.create_connection(("x", 1))


conn = dial()  # HIT typed:resource-without-with
conn.close()


def lines(path: Path) -> Generator[str]:
    with path.open(encoding="utf-8") as g:
        yield from g  # MISSED yield from
        yield g.read()  # HIT typed:resource-across-yield


class Client:
    def __init__(self) -> None:
        self.sock = socket.socket()  # HIT typed:resource-without-with


@contextmanager
def session() -> Generator[int]:
    print("open")
    yield 1  # HIT ruff:RUF075
    print("close")


class Handle:
    def __init__(self) -> None:
        self.fd = 3

    def close(self) -> None:
        self.fd = -1


h = Handle()  # MISSED an own class with close() and no __exit__
