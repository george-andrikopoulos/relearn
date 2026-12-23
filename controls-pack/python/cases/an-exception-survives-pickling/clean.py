class QuotaExceeded(Exception):
    def __init__(self, user: str, limit: int) -> None:
        super().__init__(user, limit)
        self.user, self.limit = user, limit

    def __str__(self) -> str:
        return f"{self.user} is over {self.limit}"


class Plain(Exception): ...


class Rest(OSError):
    def __init__(self, *args: object) -> None:
        super().__init__(*args)


class Kept(Exception):
    def __init__(self, *, port: int) -> None:  # allow[exception-not-rebuilt]: __reduce__ is on the base # noqa: B042
        super().__init__(port)
        self.port = port
