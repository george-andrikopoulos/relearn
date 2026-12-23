import asyncio
from collections.abc import AsyncGenerator, AsyncIterator
from contextlib import aclosing


async def rows() -> AsyncGenerator[int]:
    yield 1


async def hidden() -> AsyncIterator[int]:  # HIT typed:async-generator-hidden
    async with asyncio.timeout(5):
        yield 1  # HIT ruff:ASYNC119


async def use(given: AsyncIterator[int]) -> int:
    async for r in rows():  # HIT typed:async-generator-left-open
        return r
    it = rows()
    async for r in it:  # HIT typed:async-generator-left-open
        return r
    async for r in given:  # HIT typed:async-generator-left-open
        return r
    return sum([r async for r in hidden()])  # HIT typed:async-generator-left-open


class Body:
    async def __aiter__(self) -> AsyncGenerator[bytes]:
        yield b""


async def body(b: Body) -> bytes:
    async for part in b:  # HIT typed:async-generator-left-open
        return part
    async with aclosing(rows()) as it:
        print(it)
    it = rows()
    async for r in it:  # HIT typed:async-generator-left-open
        print(r)
    return b""


async def by_hand() -> int:
    return await anext(rows())  # HIT typed:async-generator-left-open
