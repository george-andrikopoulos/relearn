import asyncio


class Conn:
    def __init__(self) -> None:
        self.reply = asyncio.get_running_loop().create_future()
        self.half = 0

    async def wait(self) -> None:
        await self.reply  # HIT typed:cancel-reaches-shared-future

    async def send(self) -> None:
        self.half = 1  # MISSED a change in two steps: cancel_at_each_await finds it
        await asyncio.sleep(0)
        self.half = 0


async def connect(conn: Conn) -> None:
    try:
        await conn.send()
    except Exception:  # HIT typed:cancel-skips-the-undo
        conn.half = 0
        raise
