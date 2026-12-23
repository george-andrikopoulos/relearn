import asyncio
import threading
from asyncio import create_task as spawn  # HIT ruff:TID251
from concurrent.futures import ThreadPoolExecutor  # HIT ruff:TID251


async def w() -> None: ...


class S:
    def start(self) -> None:
        self.tasks = [asyncio.create_task(w())]  # HIT ruff:TID251 typed:task-without-owner


async def main() -> None:
    asyncio.create_task(w())  # HIT ruff:RUF006 ruff:TID251 mypy:unused-awaitable typed:task-without-owner
    _ = asyncio.ensure_future(w())  # HIT ruff:TID251 typed:task-without-owner
    spawn(w())  # HIT mypy:unused-awaitable typed:task-without-owner
    asyncio.get_running_loop().create_task(w())  # HIT mypy:unused-awaitable typed:task-without-owner
    await asyncio.gather(w(), w())  # HIT ruff:TID251 typed:task-without-owner
    threading.Thread(target=print).start()  # HIT ruff:TID251 typed:task-without-owner
    asyncio.get_running_loop().run_in_executor(None, print)  # HIT mypy:unused-awaitable typed:result-may-be-unread
    with ThreadPoolExecutor() as pool:
        later = asyncio.get_running_loop().run_in_executor(pool, print)  # HIT typed:result-may-be-unread
        asyncio.Task(w())  # HIT ruff:TID251 typed:task-without-owner
        print(later)
        f = pool.submit(print)  # HIT typed:result-may-be-unread
        print(f)
