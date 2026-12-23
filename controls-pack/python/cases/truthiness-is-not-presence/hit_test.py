from hypothesis import given
from hypothesis import strategies as st


def ship(qty: int | None = None) -> int:
    return qty or 10


@given(st.integers())
def test_what_was_given_is_used(qty: int) -> None:
    """qty=0"""
    assert ship(qty) == qty
