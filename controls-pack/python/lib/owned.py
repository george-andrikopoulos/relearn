"""R:every-task-has-an-owner: the only file that starts a task, a thread or a process."""

from __future__ import annotations

import asyncio
import multiprocessing
from collections.abc import Callable, Coroutine, Iterable
from concurrent.futures import Executor, ProcessPoolExecutor, ThreadPoolExecutor
from types import TracebackType


def run_all[A, R](work: Callable[[A], R], items: Iterable[A], *, workers: int, processes: bool = False) -> list[R]:
    """`work` on every item. All have finished when this returns; every failure is in the ExceptionGroup it raises."""
    # spawn, never fork: R:a-forked-child-has-locks-and-no-threads
    pool: Executor = (
        ProcessPoolExecutor(workers, mp_context=multiprocessing.get_context("spawn"))
        if processes
        else ThreadPoolExecutor(workers)
    )
    with pool:
        futures = [pool.submit(work, item) for item in items]  # allow[result-may-be-unread]: read below
    failures = [e for f in futures if (e := f.exception()) is not None]
    if failures:
        raise BaseExceptionGroup(f"{len(failures)} of {len(futures)} failed", failures)
    return [f.result() for f in futures]


class TaskOwner:
    """For a task that outlives the block that starts it: the object that lives as long holds this in `async with`.

    It keeps the reference, hands every failure to `failed` when it happens, and on the way out cancels what still
    runs and waits for it. For anything shorter use asyncio.TaskGroup.
    """

    def __init__(self, failed: Callable[[BaseException], None]) -> None:
        self._failed = failed
        self._tasks = set[asyncio.Task[None]]()

    def start(self, work: Coroutine[object, object, None], *, name: str) -> None:
        """Returns nothing, so there is no task to drop."""
        task = asyncio.create_task(work, name=name)  # allow[task-without-owner]: this is the owner
        self._tasks.add(task)
        task.add_done_callback(self._ended)

    def _ended(self, task: asyncio.Task[None]) -> None:
        self._tasks.discard(task)
        if not task.cancelled() and (error := task.exception()) is not None:
            self._failed(error)

    async def __aenter__(self) -> TaskOwner:
        return self

    async def __aexit__(
        self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None
    ) -> None:
        for task in tuple(self._tasks):
            task.cancel()
        while self._tasks:
            await asyncio.wait(tuple(self._tasks))
