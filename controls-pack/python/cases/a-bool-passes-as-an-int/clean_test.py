from hypothesis import given
from hypothesis import strategies as st

from lib.numeric import number, whole
from lib.runtime_checks import true_taken_as_number


def parse(document: dict[str, object]) -> tuple[int, float]:
    return whole(document["size"]), number(document["rate"])


@given(st.integers(), st.floats(allow_nan=False, allow_infinity=False))
def test_true_is_refused(size: int, rate: float) -> None:
    assert parse({"size": size, "rate": rate}) == (size, rate)
    assert true_taken_as_number(parse, {"size": size, "rate": rate}) == []
