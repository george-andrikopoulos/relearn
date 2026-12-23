"""R:subprocess-run-checks-its-exit: the only file that starts another program.

A command is a list, so no shell reads it. Its exit status is checked, so a failure raises. It has a time limit
and no terminal to wait for. Its output is UTF-8, whatever the machine says.
"""

from __future__ import annotations

import subprocess
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True, slots=True)
class Finished:
    code: int
    out: str
    err: str


class ChildFailed(Exception):
    def __init__(self, command: tuple[str, ...], code: int, err: str) -> None:
        super().__init__(command, code, err)
        self.command, self.code, self.err = command, code, err

    def __str__(self) -> str:
        return f"{self.command[0]} exited with {self.code}: {self.err.strip()[-500:]}"


def run(command: list[str], *, timeout: float, cwd: Path | None = None) -> str:
    """Its output. Any exit status but 0 raises ChildFailed."""
    return expect(command, codes=frozenset({0}), timeout=timeout, cwd=cwd).out


def expect(command: list[str], *, codes: frozenset[int], timeout: float, cwd: Path | None = None) -> Finished:
    """For a program whose non-zero status is an answer, such as grep's 1. Any status not named raises."""
    done = subprocess.run(
        command, check=False, capture_output=True, encoding="utf-8", errors="replace",
        stdin=subprocess.DEVNULL, timeout=timeout, cwd=cwd,
    )  # fmt: skip
    if done.returncode not in codes:
        raise ChildFailed(tuple(command), done.returncode, done.stderr)
    return Finished(done.returncode, done.stdout, done.stderr)
