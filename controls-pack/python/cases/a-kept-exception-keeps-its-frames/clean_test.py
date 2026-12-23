from lib.runtime_checks import frames_left_in_cycles


def ask() -> None:
    error = None
    try:
        raise ConnectionError
    except ConnectionError as e:
        error = e
    try:
        print(type(error))
    finally:
        del error


def test_ask() -> None:
    assert frames_left_in_cycles(ask) == []
