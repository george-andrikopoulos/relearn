from lib.guarded import Guarded
from lib.runtime_checks import lost_updates


def price() -> int:
    return 1


def test_add() -> None:
    total = Guarded(0)
    assert lost_updates(lambda: total.update(lambda n: n + price()), lambda: total.read(int)) == 0
