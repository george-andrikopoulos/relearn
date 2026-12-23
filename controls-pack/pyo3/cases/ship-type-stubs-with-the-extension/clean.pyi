from typing import Any, SupportsIndex, final

__all__ = ["DemoError", "Emitter", "Job", "PortOutOfRange", "StartedBeforeFork", "busy", "parse_port", "schedule"]

class DemoError(Exception):
    """
    `create_exception!` leaves its name out of the generated stub, so each exception is a class.
    """
    def __new__(cls, /, *_args) -> DemoError: ...

@final
class Emitter:
    def __new__(cls, /) -> Emitter: ...
    def __reduce__(self, /) -> None:
        """
        It holds functions of the caller, so it stays in its process.
        """
    def on(self, /, handler: Any) -> None: ...

@final
class Job:
    """
    Work that takes a time that the user chooses.
    """
    def __eq__(self, value: object, /) -> bool: ...
    def __getnewargs__(self, /) -> tuple[int]: ...
    def __ne__(self, value: object, /) -> bool: ...
    def __new__(cls, /, ms: SupportsIndex) -> Job: ...
    def compute(self, /) -> int:
        """
        Computes.
        """
    def wait(self, /) -> None:
        """
        Waits for something outside.
        """

@final
class PortOutOfRange(DemoError):
    def __new__(cls, /, *args) -> PortOutOfRange: ...

@final
class StartedBeforeFork(DemoError):
    """
    The threads belong to the process that forked this one. Use the start method `spawn` or `forkserver`.
    """
    def __new__(cls, /, *args) -> StartedBeforeFork: ...

def busy(ms: SupportsIndex) -> int: ...

def parse_port(text: str) -> int:
    """
    A port from its text.
    """

def schedule(name: str, port: SupportsIndex | None = None) -> str: ...
