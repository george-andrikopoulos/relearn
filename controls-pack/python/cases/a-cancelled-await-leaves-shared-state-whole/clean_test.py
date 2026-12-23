import asyncio
import zlib

from lib.runtime_checks import cancel_at_each_await


class Conn:
    def __init__(self) -> None:
        self.lock, self.zip, self.sent = asyncio.Lock(), zlib.compressobj(), list[bytes]()
        self.tasks = set[asyncio.Task[None]]()

    async def write(self, data: bytes) -> None:
        async with self.lock:
            chunk = self.zip.compress(data) + self.zip.flush(zlib.Z_SYNC_FLUSH)
            await asyncio.sleep(0)
            self.sent.append(chunk)

    async def send(self, data: bytes) -> None:
        task = asyncio.create_task(self.write(data))  # the task takes the lock, so it also keeps it
        self.tasks.add(task)
        task.add_done_callback(self.tasks.discard)
        await asyncio.shield(task)


async def readable(c: Conn) -> None:
    await c.send(b"second " * 9)
    d = zlib.decompressobj()
    assert b"".join(d.decompress(x) for x in c.sent).endswith(b"second " * 9)


def test_send() -> None:
    assert asyncio.run(cancel_at_each_await(Conn, lambda c: c.send(b"first"), readable)) == []
