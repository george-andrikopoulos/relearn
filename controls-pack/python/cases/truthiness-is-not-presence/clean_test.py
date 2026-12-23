from hypothesis import given
from hypothesis import strategies as st


def ship(qty: int | None = None) -> int:
    return 10 if qty is None else qty


@given(st.integers())
def test_what_was_given_is_used(qty: int) -> None:
    assert ship(qty) == qty
