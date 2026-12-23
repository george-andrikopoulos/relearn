import json
from collections.abc import Collection, Iterable, Sequence

from lib.shapes import SequenceNotStr


def load(fields: Sequence[str]) -> set[str]:  # HIT typed:bare-string-fits
    return set(fields)


def names(fields: list[str] | tuple[str, ...]) -> int:
    return len(fields)


def any_sequence(fields: SequenceNotStr[str]) -> int:
    return len(fields)


names("chat_id")  # HIT mypy:arg-type
names(("chat_id"))  # HIT mypy:arg-type
any_sequence("chat_id")  # HIT mypy:arg-type
",".join("abc")  # HIT typed:string-passed-as-list


class Settings:
    allowed: Collection[str] = ("a",)  # HIT typed:bare-string-fits


def wrap(value: str | list[str]) -> list[str]:
    for v in value:  # HIT typed:string-or-list-iterated
        print(v)
    return list(value)  # HIT typed:letters-of-a-string


hosts = json.loads('{"hosts": "abc"}')["hosts"]  # HIT typed:any-trusted


def show(hosts: Iterable[object]) -> list[object]:  # MISSED an iterable of something wider than str
    return list(hosts)


show("abc")  # MISSED


class Operator:
    template_ext = (".txt")  # HIT typed:string-for-a-list
