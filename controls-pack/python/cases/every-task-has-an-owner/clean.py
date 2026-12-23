import asyncio

from lib.owned import TaskOwner, run_all


async def w() -> None: ...


def report(error: BaseException) -> None:
    print(error)


async def main() -> None:
    async with asyncio.TaskGroup() as tg:
        tg.create_task(w())
    async with TaskOwner(report) as background:
        background.start(w(), name="w")


print(run_all(abs, [-1], workers=2))
