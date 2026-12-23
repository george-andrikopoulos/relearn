from hypothesis import given
from hypothesis import strategies as st

from lib.runtime_checks import lost_by_pickling


class BadPort(Exception):
    def __init__(self, port: int) -> None:
        super().__init__(port)
        self.port = port

    def __str__(self) -> str:
        return f"port out of range: {self.port}"


@given(st.integers())
def test_same_exception(port: int) -> None:
    assert lost_by_pickling(BadPort(port)) is None
