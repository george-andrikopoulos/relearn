"""Checks on a built extension, through `import`, as its users meet it. Needs Python 3.12, pytest and hypothesis.

The stub in the wheel names every function, so a function added later is checked without a new test.
"""

import gc
import importlib.metadata
import inspect
import sys
import threading
import time
import typing
import weakref
from collections.abc import Callable, Iterator
from pathlib import Path
from types import ModuleType, UnionType

from hypothesis import given, settings
from hypothesis import strategies as st

type Call = Callable[..., object]

st.register_type_strategy(typing.SupportsIndex, st.integers())
ODD = st.none() | st.booleans() | st.integers() | st.floats() | st.text() | st.binary() | st.lists(st.integers())


def stub_of(module: ModuleType) -> dict[str, object]:
    """What the stub declares. A stub is Python, so it runs; a name it leaves open is refused."""
    path = Path(str(module.__file__)).with_suffix(".pyi")
    if not path.exists():
        raise AssertionError("no stub in the wheel, so every value from the module is Any")
    text = path.read_text(encoding="utf-8")
    if "__getattr__" in text or "Incomplete" in text:
        raise AssertionError(f"{path.name} leaves names open, so a checker takes any of them")
    if not path.with_name("py.typed").exists():
        raise AssertionError("no py.typed beside the stub, so a checker ignores it")
    declared: dict[str, object] = {"__name__": module.__name__}
    exec(compile("from __future__ import annotations\n" + text, str(path), "exec"), declared)  # noqa: S102
    return declared


def functions(module: ModuleType) -> list[str]:
    return [n for n, f in vars(module).items() if inspect.isbuiltin(f) and not n.startswith("_")]


def never_panics(function: Call, examples: int = 100) -> None:
    """R:a-panic-never-crosses-into-python: whatever Python passes, `except Exception` catches the failure."""
    size = len(inspect.signature(function).parameters)

    @settings(max_examples=examples, deadline=None)
    @given(st.lists(ODD, min_size=size, max_size=size))
    def law(args: list[object]) -> None:
        try:
            function(*args)
        except Exception:  # noqa: BLE001, S110
            pass  # a PanicException is a BaseException, so it goes past this

    law()


def is_declared(value: object, hint: object) -> bool:
    origin = typing.get_origin(hint)
    if hint is typing.Any or hint is object:
        return True
    if hint is None or hint is type(None):
        return value is None
    if origin in (typing.Union, UnionType):
        return any(is_declared(value, h) for h in typing.get_args(hint))
    kind = origin or hint
    return isinstance(kind, type) and isinstance(value, kind)


def keeps_its_stub(module: ModuleType, name: str, examples: int = 100) -> None:
    """R:ship-type-stubs-with-the-extension: called with the types its stub names, it takes them and returns that type.

    It also calls each function with values that have the right type, which `never_panics` seldom does."""
    stub, function = stub_of(module), getattr(module, name)
    hints = typing.get_type_hints(stub[name], stub)
    returns = hints.pop("return")

    @settings(max_examples=examples, deadline=None)
    @given(st.fixed_dictionaries({k: st.from_type(h) for k, h in hints.items()}))
    def law(args: dict[str, object]) -> None:
        try:
            value = function(*(args[k] for k in hints))
        except TypeError as e:
            raise AssertionError(f"{name} refuses a type that its stub names: {e}") from e
        except Exception:  # noqa: BLE001
            return
        assert is_declared(value, returns), f"{name} returned {type(value).__name__}, and its stub says {returns}"  # noqa: S101

    law()


def is_collected(make: Call, method: str) -> bool:
    """R:a-pyclass-holding-python-objects-traverses-them: a cycle through the object is freed."""
    subject = make()
    getattr(subject, method)(lambda keep=subject: keep)
    alive = weakref.ref(subject)
    del subject
    gc.collect()
    return alive() is None


def longest_pause(call: Callable[[], object]) -> float:
    """R:detach-from-the-interpreter-for-long-rust-work: the longest time, in seconds, that no other thread ran."""
    pauses, done = [0.0], threading.Event()

    def other() -> None:
        last = time.perf_counter()
        while not done.is_set():
            time.sleep(0.001)
            now = time.perf_counter()
            pauses.append(now - last)
            last = now

    thread = threading.Thread(target=other)
    thread.start()
    time.sleep(0.02)
    call()
    done.set()
    thread.join()
    return max(pauses)


def is_installed(module: ModuleType) -> bool:
    """R:test-the-extension-through-python: the module under test is a file of an installed distribution."""
    file = Path(str(module.__file__)).resolve()
    names = importlib.metadata.packages_distributions().get(module.__name__.partition(".")[0], [])
    installed = (importlib.metadata.distribution(n) for n in names)
    return any(file == Path(str(d.locate_file(f))).resolve() for d in installed for f in d.files or [])


class Calls:
    """R:test-the-extension-through-python: which names of the module did Python code call? Uses sys.monitoring."""

    def __init__(self, module: ModuleType) -> None:
        self._module = module
        self._seen = set[str]()

    def _call(self, _code: object, _at: int, target: object, _first: object) -> object:
        owner = getattr(target, "__objclass__", None) or type(getattr(target, "__self__", None))
        name = getattr(target, "__name__", "")
        self._seen |= {name, f"{owner.__name__}.{name}"}
        return None

    def __enter__(self) -> typing.Self:
        m = sys.monitoring
        m.use_tool_id(4, "extension calls")
        m.register_callback(4, m.events.CALL, self._call)
        m.set_events(4, m.events.CALL)
        return self

    def __exit__(self, *_: object) -> None:
        sys.monitoring.set_events(4, 0)
        sys.monitoring.free_tool_id(4)

    def exposed(self) -> Iterator[str]:
        for name, value in vars(self._module).items():
            if name.startswith("_") or isinstance(value, ModuleType):
                continue
            if not isinstance(value, type):
                yield name
            elif not issubclass(value, BaseException):
                yield name
                yield from (f"{name}.{n}" for n, m in vars(value).items() if inspect.ismethoddescriptor(m) and n[0] != "_")

    def missed(self) -> list[str]:
        return sorted(set(self.exposed()) - self._seen)
