from lib.runtime_checks import frames_left_in_cycles


def ask() -> None:
    error = None
    try:
        raise ConnectionError
    except ConnectionError as e:
        error = e
    print(type(error))


def test_ask() -> None:
    """['ask'] == []"""
    assert frames_left_in_cycles(ask) == []
