from typing import Any, SupportsIndex, final

__all__ = ["DemoError", "Emitter", "PortOutOfRange", "busy", "parse_port", "schedule"]

class DemoError(Exception):
    """
    `create_exception!` leaves its name out of the generated stub, so each exception is a class.
    """
    def __new__(cls, /, *_args) -> DemoError: ...

@final
class Emitter:
    def __new__(cls, /) -> Emitter: ...
    def on(self, /, handler: Any) -> None: ...

@final
class PortOutOfRange(DemoError):
    def __new__(cls, /, *args) -> PortOutOfRange: ...

def busy(ms: SupportsIndex) -> int: ...

def parse_port(text: str) -> int:
    """
    A port from its text.
    """

def schedule(name: str, port: SupportsIndex | None = None) -> str: ...
