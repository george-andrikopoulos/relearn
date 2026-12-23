from lib.owned import run_all


def test_spawn_with_a_thread() -> None:
    assert run_all(abs, [-1, -2], workers=2, processes=True) == [1, 2]
    assert run_all(abs, [-1, -2], workers=2) == [1, 2]
