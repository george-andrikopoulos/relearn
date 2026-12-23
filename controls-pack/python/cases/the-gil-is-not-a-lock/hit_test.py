from lib.runtime_checks import lost_updates

total = 0


def price() -> int:
    return 1


def add() -> None:
    global total
    total = total + price()  # read, call, write: another thread can run during the call


def test_add() -> None:
    """lost ="""
    lost = lost_updates(add, lambda: total)
    print("lost =", lost)
    assert lost == 0
