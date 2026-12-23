import asyncio


class Conn:
    def __init__(self) -> None:
        self.reply: asyncio.Future[int] = asyncio.get_running_loop().create_future()

    async def wait(self) -> int:
        return await asyncio.shield(self.reply)


async def undone(state: dict[str, int]) -> None:
    try:
        await asyncio.sleep(0)
    except BaseException:
        state["half"] = 0
        raise


async def ended(state: dict[str, int]) -> None:
    try:
        await asyncio.sleep(0)
    finally:
        state["half"] = 0
