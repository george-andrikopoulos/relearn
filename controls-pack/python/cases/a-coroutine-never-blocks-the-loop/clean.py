import asyncio
from pathlib import Path


def load() -> str:
    return Path("f").read_text(encoding="utf-8")


async def fetch() -> int:
    return 1


async def poll() -> None:
    await asyncio.sleep(5)
    print(await asyncio.to_thread(load), await fetch())
