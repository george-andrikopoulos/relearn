import asyncio
from collections.abc import AsyncGenerator, Callable


async def rows() -> AsyncGenerator[int]:
    try:
        yield 1
        yield 2
    finally:
        await asyncio.sleep(0)


async def first(source: Callable[[], AsyncGenerator[int]]) -> int:
    it = source()  # bound to a name first, and typed: the runtime sees this one either way
    async for row in it:
        return row
    return 0


def test_left_early() -> None:
    """left open"""
    assert asyncio.run(first(rows)) == 1
