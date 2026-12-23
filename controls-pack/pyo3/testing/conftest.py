"""Fails the run if a name that the extension exposes was never called."""

from collections.abc import Generator

import demo
import extension
import pytest


@pytest.hookimpl(wrapper=True)
def pytest_runtestloop(session: pytest.Session) -> Generator[None, object, object]:
    with extension.Calls(demo) as calls:
        result = yield
    if missed := calls.missed():
        session.testsfailed += 1
        print(f"\nno test calls: {', '.join(missed)}")
    return result
