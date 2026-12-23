import asyncio
import time


def helper() -> None:
    time.sleep(0.01)


def test_off_the_loop() -> None:
    async def main() -> None:
        await asyncio.sleep(0.01)
        await asyncio.to_thread(helper)

    asyncio.run(main())


def test_network() -> None:
    async def main() -> None:
        async def serve(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
            writer.write(await reader.readline())
            writer.close()
            await writer.wait_closed()

        async with await asyncio.start_server(serve, "127.0.0.1", 0) as server:
            port = server.sockets[0].getsockname()[1]
            reader, writer = await asyncio.open_connection("127.0.0.1", port)
            writer.write(b"x\n")
            assert await reader.readline() == b"x\n"
            writer.close()
            await writer.wait_closed()

    asyncio.run(main())


def test_blocking_outside_a_loop() -> None:
    helper()
