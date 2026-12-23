"""Each test passes on its own; the plugin must fail each."""
import asyncio
import subprocess
import sys
import time


def helper() -> None:
    time.sleep(0.01)


def test_sleep_in_a_helper() -> None:
    """time.sleep"""
    async def main() -> None:
        helper()

    asyncio.run(main())


def test_long_computation() -> None:
    """held the event loop"""
    async def main() -> None:
        end = time.perf_counter() + 0.25
        while time.perf_counter() < end:
            pass

    asyncio.run(main())


def test_child() -> None:
    """subprocess.Popen"""
    async def main() -> None:
        subprocess.run([sys.executable, "-c", ""], check=True)

    asyncio.run(main())


def test_file() -> None:
    """open("""
    async def main() -> None:
        with open(__file__, encoding="utf-8") as f:
            f.read()

    asyncio.run(main())


async def fetch() -> int:
    return 1


def test_never_awaited() -> None:
    """PytestUnraisableExceptionWarning"""
    async def main() -> None:
        fetch()

    asyncio.run(main())
