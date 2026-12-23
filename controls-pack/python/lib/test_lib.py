"""The files in lib/ do what their docstrings say."""

from __future__ import annotations

import asyncio
import pickle
import sys
import threading
from datetime import UTC, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest
from hypothesis import given
from hypothesis import strategies as st

from lib.child import ChildFailed, expect, run
from lib.instant import Instant, NoZone
from lib.owned import TaskOwner, run_all
from lib.shapes import several

OFFSETS = st.integers(-14 * 60, 14 * 60).map(lambda m: timezone(timedelta(minutes=m)))
WHEN = st.datetimes(min_value=datetime(1971, 1, 1), max_value=datetime(9000, 1, 1))


@given(WHEN)
def test_a_naive_value_is_no_instant(naive: datetime) -> None:
    with pytest.raises(NoZone):
        Instant(naive)
    with pytest.raises(NoZone):
        Instant.parse(naive.isoformat())


@given(WHEN, OFFSETS, OFFSETS)
def test_an_instant_does_not_remember_its_zone(naive: datetime, a: timezone, b: timezone) -> None:
    moment = naive.replace(tzinfo=a)
    assert Instant(moment) == Instant(moment.astimezone(b)) == Instant.parse(moment.isoformat())


def test_time_that_passed_across_a_clock_change() -> None:
    zone = ZoneInfo("Europe/London")
    before, after = Instant.local(zone, 2026, 3, 28, 12), Instant.local(zone, 2026, 3, 29, 12)
    assert after - before == timedelta(hours=23)
    assert Instant(datetime(2026, 7, 1, tzinfo=UTC)).show(zone) == "2026-07-01 01:00"


def test_child() -> None:
    assert run([sys.executable, "-c", "import sys; print(sys.argv[1])", "a b; $(c)"], timeout=60).strip() == "a b; $(c)"
    with pytest.raises(ChildFailed) as failed:
        run([sys.executable, "-c", "import sys; sys.exit(3)"], timeout=60)
    assert failed.value.code == 3
    assert str(pickle.loads(pickle.dumps(failed.value))) == str(failed.value)
    assert expect([sys.executable, "-c", "import sys; sys.exit(3)"], codes=frozenset({0, 3}), timeout=60).code == 3


def test_run_all_raises_every_failure() -> None:
    with pytest.raises(ExceptionGroup) as group:
        run_all(int, ["1", "x", "y"], workers=2)
    assert len(group.value.exceptions) == 2
    assert threading.active_count() == 1


def test_task_owner() -> None:
    errors, ended = list[BaseException](), list[str]()

    async def fails() -> None:
        raise ValueError("x")

    async def runs_on() -> None:
        try:
            await asyncio.sleep(3600)
        finally:
            ended.append("cancelled")

    async def main() -> None:
        async with TaskOwner(errors.append) as owner:
            owner.start(fails(), name="fails")
            owner.start(runs_on(), name="runs on")
            await asyncio.sleep(0.01)
            assert [str(e) for e in errors] == ["x"]

    asyncio.run(main())
    assert ended == ["cancelled"]


def test_several() -> None:
    assert several(["a", "b"]) == ("a", "b")
    with pytest.raises(TypeError):
        several("ab")
