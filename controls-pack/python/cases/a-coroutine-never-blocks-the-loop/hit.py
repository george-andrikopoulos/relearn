import asyncio
import time
import urllib.request
from pathlib import Path


class Store:
    def load(self) -> str:
        return Path("f").read_text(encoding="utf-8")


def two_down() -> str:
    return Store().load()


def one_down() -> str:
    return two_down()


async def fetch() -> int:
    return 1


async def poll(store: Store) -> None:
    time.sleep(5)  # HIT ruff:ASYNC251 typed:blocks-the-loop
    urllib.request.urlopen("http://x")  # HIT ruff:ASYNC210 typed:blocks-the-loop
    Path("f").read_bytes()  # HIT ruff:ASYNC240 typed:blocks-the-loop
    one_down()  # HIT typed:blocks-the-loop
    store.load()  # HIT typed:blocks-the-loop
    fetch()  # HIT mypy:unused-coroutine
    x = sum(i * i for i in range(10**8))  # MISSED a long computation: the runtime guard finds it
    print(x)
    await asyncio.sleep(1)
