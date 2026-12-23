"""Checks no linter can make. Each returns findings, so a test asserts on an empty result."""
import asyncio
import gc
import pickle
import sys
import threading
import types
from collections.abc import Awaitable, Callable, Generator
from typing import Any


class _CancelAt:
    """Await `coro`, and cancel the current task at its `at`-th suspension, as Task.cancel() does."""

    def __init__(self, coro: Any, at: int) -> None:
        self.coro, self.at, self.reached = coro, at, False

    def __await__(self) -> Generator[Any, Any, Any]:
        n, step = 0, self.coro.__await__()
        send, arg = step.send, None
        while True:
            try:
                waiting = send(arg)
            except StopIteration as done:
                return done.value
            n += 1
            if n == self.at:
                self.reached = True
                task = asyncio.current_task()
                assert task is not None
                task.cancel()
            try:
                arg = yield waiting
                send = step.send
            except BaseException as error:
                send, arg = step.throw, error


async def cancel_at_each_await[T](
    make: Callable[[], T], act: Callable[[T], Awaitable[Any]], still_works: Callable[[T], Awaitable[None]]
) -> list[str]:
    """Cancel `act` at its 1st, 2nd, ... await on a fresh object, then require `still_works`."""
    broken: list[str] = []
    for at in range(1, 1000):
        subject = make()
        probe = _CancelAt(act(subject), at)

        async def run(probe: _CancelAt = probe) -> None:
            await probe

        await asyncio.gather(asyncio.create_task(run()), return_exceptions=True)
        if not probe.reached:
            return broken
        try:
            await asyncio.wait_for(still_works(subject), 2)
        except Exception as error:
            broken.append(f"cancelled at await {at}: {error!r}")
    raise RuntimeError("more than 1000 awaits")


def frames_left_in_cycles(act: Callable[[], Any]) -> list[str]:
    """Names of the functions whose frames only the cyclic collector could free after `act`."""
    gc.collect()
    was, flags = gc.isenabled(), gc.get_debug()
    gc.disable()
    gc.set_debug(gc.DEBUG_SAVEALL)
    try:
        act()
        gc.collect()
        return sorted({t.tb_frame.f_code.co_name for t in gc.garbage if isinstance(t, types.TracebackType)})
    finally:
        gc.set_debug(flags)
        gc.garbage.clear()
        gc.collect()
        if was:
            gc.enable()


def lost_by_pickling(error: BaseException) -> str | None:
    """None if `error` comes back from pickle with the same type, text and attributes."""
    try:
        back = pickle.loads(pickle.dumps(error))
    except Exception as failure:
        return f"{type(error).__name__}: {failure!r}"
    same = type(back) is type(error) and str(back) == str(error) and vars(back) == vars(error)
    return None if same else f"{type(error).__name__}: {error!r} came back as {back!r}"


def lost_updates(step: Callable[[], object], total: Callable[[], int], *, threads: int = 8, times: int = 20_000) -> int:
    """How many of `threads * times` calls of `step`, each of which should add 1, are missing from `total()`.

    The threads switch as often as CPython allows. On a build with the GIL a bare `n += 1` still loses nothing, so run
    this on a free-threaded build (3.14t) as well.
    """
    before, start = total(), threading.Barrier(threads)

    def work() -> None:
        start.wait()
        for _ in range(times):
            step()

    interval = sys.getswitchinterval()
    sys.setswitchinterval(1e-6)
    try:
        crowd = [threading.Thread(target=work) for _ in range(threads)]
        for t in crowd:
            t.start()
        for t in crowd:
            t.join()
    finally:
        sys.setswitchinterval(interval)
    return threads * times - (total() - before)


def true_taken_as_number(parse: Callable[[Any], object], document: Any) -> list[str]:
    """R:a-bool-passes-as-an-int: put True in place of each number of a valid `document`; name the places `parse` accepts.

    `document` is what a JSON or YAML reader gives. `parse` must refuse by raising ValueError or TypeError.
    """
    parse(document)  # or every refusal below would prove nothing
    taken: list[str] = []

    def places(node: Any, path: str, rebuild: Callable[[Any], Any]) -> None:
        if isinstance(node, dict):
            for k, v in node.items():
                places(v, f"{path}.{k}", lambda new, k=k: rebuild({**node, k: new}))
        elif isinstance(node, list):
            for i, v in enumerate(node):
                places(v, f"{path}[{i}]", lambda new, i=i: rebuild([*node[:i], new, *node[i + 1 :]]))
        elif type(node) in (int, float):
            try:
                parse(rebuild(True))
            except (ValueError, TypeError):
                return
            taken.append(path or "the document")

    places(document, "", lambda new: new)
    return taken


class Stranger:
    """A type that did not exist when the operator was written."""

    __slots__ = ()


def answers_for_strangers(value: object) -> list[str]:
    """R:an-operator-returns-notimplemented: the operators of `value`, written in Python, that do not pass a stranger on."""
    names = ["add", "sub", "mul", "matmul", "truediv", "floordiv", "mod", "divmod", "pow", "lshift", "rshift", "and", "xor", "or"]
    wrong: list[str] = []
    for name in [f"__{p}{n}__" for n in names for p in ("", "r", "i")] + [f"__{n}__" for n in ("eq", "ne", "lt", "le", "gt", "ge")]:
        operator = getattr(type(value), name, None)
        if not isinstance(operator, types.FunctionType):
            continue  # not defined, or one of C, which does it right
        try:
            answer = operator(value, Stranger())
        except Exception as error:
            wrong.append(f"{name} raised {type(error).__name__}")
        else:
            if answer is not NotImplemented:
                wrong.append(f"{name} answered {answer!r}")
    return wrong
