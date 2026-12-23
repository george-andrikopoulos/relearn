"""A pytest plugin (`-p lib.runtime_guards`) that fails the test in which one of these happens.

R:a-coroutine-never-blocks-the-loop       a blocking call, or 100 ms without an await, on the thread of a running loop
R:close-an-async-generator-with-aclosing  an async generator left for the garbage collector to close
R:a-forked-child-has-locks-and-no-threads a fork in a process with more than one thread

It sees what the test runs, through any depth of helpers and libraries, which is what the static checks do not see.
"""

from __future__ import annotations

import asyncio
import logging
import os
import sys
import threading
from collections.abc import Callable, Generator
from types import AsyncGeneratorType, FrameType
from typing import override

import pytest

SLOW_SECONDS = 0.1
BLOCKING = frozenset(
    ("time.sleep", "socket.getaddrinfo", "socket.gethostbyname", "subprocess.Popen", "os.system", "sqlite3.connect",
     "http.client.connect", "http.client.send", "urllib.Request", "open")
)  # fmt: skip
# asyncio starts children itself, and an import or a traceback reads source files.
EXEMPT = ("asyncio", "importlib", "<frozen importlib", "linecache", "_pytest", "pluggy", "logging")

_problems = list[str]()
_watching = False


def _loop_here() -> bool:
    return asyncio.events._get_running_loop() is not None


def _exempt(frame: FrameType | None) -> bool:
    """Whether the standard library made this call on its own account."""
    while frame is not None:
        path = frame.f_code.co_filename.replace("\\", "/")
        if any(f"/{e}/" in path or f"/{e}.py" in path or path.startswith(e) for e in EXEMPT):
            return "/asyncio/events.py" not in path and "/asyncio/runners.py" not in path
        frame = frame.f_back
        if frame is not None and frame.f_code.co_name == "_run":
            return False
    return False


def _audit(event: str, args: tuple[object, ...]) -> None:
    if not _watching:
        return
    if event in ("os.fork", "os.forkpty") and threading.active_count() > 1:
        others = [t.name for t in threading.enumerate() if t is not threading.current_thread()]
        _problems.append(f"fork with threads running: {others}")
        # An exception here stops the fork before it happens, on every version.
        raise RuntimeError(_problems[-1])
    if event == "socket.connect" and _loop_here() and getattr(args[0], "gettimeout", lambda: 0)() != 0:
        _problems.append("socket.connect on a blocking socket, in the event loop's thread")
    elif event in BLOCKING and _loop_here() and not _exempt(sys._getframe(1)):
        _problems.append(f"{event}{args[:1]!r} blocks the event loop")


class _SlowSteps(logging.Handler):
    @override
    def emit(self, record: logging.LogRecord) -> None:
        text = record.getMessage()
        if _watching and text.startswith("Executing") and "took" in text:
            _problems.append(f"held the event loop: {text}")


def _watch_generators(install: Callable[..., None]) -> Callable[..., None]:
    def set_hooks(
        firstiter: Callable[[AsyncGeneratorType[object, object]], None] | None = None,
        finalizer: Callable[[AsyncGeneratorType[object, object]], None] | None = None,
    ) -> None:
        def left_open(generator: AsyncGeneratorType[object, object]) -> None:
            if _watching:
                _problems.append(f"async generator {generator.__qualname__} was left open: contextlib.aclosing")
            if finalizer is not None:
                finalizer(generator)

        install(firstiter=firstiter, finalizer=left_open if finalizer is not None else None)

    return set_hooks


def pytest_configure(config: pytest.Config) -> None:
    os.environ["PYTHONASYNCIODEBUG"] = "1"  # read by each new loop; it logs a step longer than 100 ms
    logging.getLogger("asyncio").addHandler(_SlowSteps())
    sys.addaudithook(_audit)
    sys.set_asyncgen_hooks = _watch_generators(sys.set_asyncgen_hooks)


@pytest.hookimpl(wrapper=True)
def pytest_runtest_call(item: pytest.Item) -> Generator[None, object, object]:
    global _watching  # noqa: PLW0603  one test runs at a time in a pytest process
    _problems.clear()
    _watching = True
    try:
        result = yield
    finally:
        _watching = False
    if _problems:
        pytest.fail("; ".join(dict.fromkeys(_problems)), pytrace=False)
    return result
