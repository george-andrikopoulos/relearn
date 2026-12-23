"""Copy this and conftest.py, and put the name of your module for `demo`. Run it with the built wheel installed."""

import demo
import extension
import pytest

EACH = extension.functions(demo)
# Classes that keep a callback, with the method that takes it.
HOLDERS = [(getattr(demo, name), "on") for name in ("Emitter", "Leaky") if hasattr(demo, name)]
# Calls that take long, at a size where they do.
LONG = [(getattr(demo, name), (200,)) for name in ("busy", "busy_attached") if hasattr(demo, name)]


@pytest.mark.parametrize("name", EACH)
def test_never_panics(name: str) -> None:
    extension.never_panics(getattr(demo, name), 60)


@pytest.mark.parametrize("name", EACH)
def test_keeps_its_stub(name: str) -> None:
    extension.keeps_its_stub(demo, name, 60)


@pytest.mark.parametrize(("make", "method"), HOLDERS)
def test_is_collected(make: extension.Call, method: str) -> None:
    assert extension.is_collected(make, method)


@pytest.mark.parametrize(("call", "args"), LONG)
def test_others_run(call: extension.Call, args: tuple[int]) -> None:
    assert extension.longest_pause(lambda: call(*args)) < 0.1


def test_is_installed() -> None:
    assert extension.is_installed(demo), "not a file of an installed distribution"


def test_an_error_has_its_type_and_its_value() -> None:
    with pytest.raises(demo.PortOutOfRange) as caught:
        demo.parse_port("70000")
    assert isinstance(caught.value, demo.DemoError)
    assert caught.value.args == ("70000",)
