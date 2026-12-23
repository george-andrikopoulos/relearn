from dataclasses import dataclass


class KeywordOnly(Exception):
    def __init__(self, *, port: int) -> None:  # HIT flake8:B042
        super().__init__(f"port out of range: {port}")
        self.port = port


class TextOnly(Exception):
    def __init__(self, user: str, limit: int) -> None:  # HIT flake8:B042
        super().__init__(f"{user} is over {limit}")


class NotPassed(Exception):
    def __init__(self, user: str, limit: int) -> None:  # HIT flake8:B042
        super().__init__(user)


class Problem(NotPassed):
    def __init__(self, user: str, limit: int) -> None:  # HIT typed:exception-not-rebuilt
        super().__init__(limit, user)  # type: ignore[arg-type]


@dataclass
class Record(Exception):  # HIT typed:exception-not-rebuilt
    port: int


class Below(KeywordOnly):
    def __init__(self, host: str) -> None:  # HIT flake8:B042
        super().__init__(port=1)
        self.host = host
