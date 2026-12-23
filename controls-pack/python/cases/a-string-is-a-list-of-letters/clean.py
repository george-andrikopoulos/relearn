from lib.shapes import SequenceNotStr, several


def load(fields: SequenceNotStr[str]) -> frozenset[str]:
    return frozenset(several(fields))


def wrap(value: str | list[str]) -> list[str]:
    return [value] if isinstance(value, str) else value


print(load(["chat_id"]), load(("a", "b")), ",".join(["a"]), list("abc"))


class Operator:
    template_ext = (".txt",)
    name = "operator"
