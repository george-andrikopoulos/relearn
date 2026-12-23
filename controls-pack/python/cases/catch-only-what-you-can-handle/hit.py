def helper() -> None:
    print()


def a() -> None:
    try:
        print()
    except:  # HIT ruff:E722
        print("x")
    try:
        print()
    except Exception:  # HIT ruff:BLE001
        print("y")
    try:
        print()
    except BaseException:  # HIT ruff:BLE001
        print("z")
    try:
        print()
    except OSError:  # HIT ruff:S110
        pass
    try:
        print()
    except ValueError as e:
        raise RuntimeError("w")  # HIT ruff:B904
    try:
        helper()
    except AttributeError:  # HIT typed:own-bug-caught
        print("no such method")
    try:  # HIT ruff:PLW0717
        print(1)
        print(2)
        print(3)
        print(4)
        print(5)
        print(6)
    except OSError:
        print("which one?")


def b() -> None:
    raise Exception("something")  # HIT ruff:TRY002


def c() -> int:
    try:
        return int("x")
    except ValueError:  # MISSED a named exception turned into a wrong answer
        return 0
