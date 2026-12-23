from lib.runtime_checks import lost_by_pickling


class BadPort(Exception):
    def __init__(self, *, port: int) -> None:
        super().__init__(f"port out of range: {port}")
        self.port = port


class Silent(Exception):
    def __init__(self, port: int) -> None:
        super().__init__(f"port out of range: {port}")


def test_keyword_only() -> None:
    """BadPort: TypeError"""
    assert lost_by_pickling(BadPort(port=7)) is None


def test_message_in_the_message() -> None:
    """came back as"""
    assert lost_by_pickling(Silent(7)) is None
