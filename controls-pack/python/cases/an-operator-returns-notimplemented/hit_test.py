from lib.runtime_checks import answers_for_strangers


class Tag:
    def __init__(self, name: str) -> None:
        self.name = name

    def __hash__(self) -> int:
        return hash(self.name)

    def __eq__(self, other: object) -> bool:
        return self.name == str(other)

    def __or__(self, other: object) -> str:
        return self.name + repr(vars(other))


def test_a_tag_asks_the_other() -> None:
    """__or__ raised TypeError"""
    assert answers_for_strangers(Tag("x")) == []
