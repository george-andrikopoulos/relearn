import asyncio
from collections.abc import AsyncGenerator
from contextlib import aclosing


async def rows() -> AsyncGenerator[int]:
    try:
        yield 1
        yield 2
    finally:
        await asyncio.sleep(0)


async def first() -> int:
    async with aclosing(rows()) as it:
        async for row in it:
            return row
    return 0


async def everything() -> int:
    return sum([row async for row in rows()])


def test_closed() -> None:
    assert asyncio.run(first()) == 1
    assert asyncio.run(everything()) == 3
