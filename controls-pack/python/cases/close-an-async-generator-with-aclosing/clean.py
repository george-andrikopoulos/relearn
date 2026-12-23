import asyncio
from collections.abc import AsyncGenerator
from contextlib import aclosing, asynccontextmanager


async def rows() -> AsyncGenerator[int]:
    yield 1


@asynccontextmanager
async def session() -> AsyncGenerator[int]:
    async with asyncio.timeout(5):
        yield 1


async def lines(reader: asyncio.StreamReader) -> None:
    async for line in reader:
        print(line)


async def use() -> int:
    async with aclosing(rows()) as it:
        async for r in it:
            return r
    async with session() as s:
        return s
