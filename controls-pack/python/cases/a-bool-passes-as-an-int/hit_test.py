from lib.runtime_checks import true_taken_as_number


def parse(document: dict[str, object]) -> int:
    limits = document["limits"]
    assert isinstance(limits, dict)
    size = limits["size"]
    if not isinstance(size, int):
        raise TypeError("size")
    return size


def test_a_field_deep_in_the_document() -> None:
    """['.limits.size']"""
    assert true_taken_as_number(parse, {"name": "x", "limits": {"size": 3}}) == []
