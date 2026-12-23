from collections.abc import Callable, Iterator

handlers: list[Callable[[], None]] = []
late: list[Iterator[int]] = []
for i in range(3):
    handlers.append(lambda: print(i))  # HIT ruff:B023

    def show() -> None:
        print(i)  # HIT ruff:B023

    handlers.append(show)
    late.append(x for x in range(9) if x > i)  # HIT typed:late-binding
    late.append(filter(lambda x: x > i, range(9)))  # HIT typed:late-binding

    def with_default(f: Callable[[], None] = lambda: print(i)) -> None:  # HIT typed:late-binding
        f()

    class Handler:
        def run(self) -> int:  # HIT typed:late-binding
            return i
comp = [lambda: print(j) for j in range(3)]  # HIT ruff:B023
n = 0
while n < 3:
    line = str(n)
    handlers.append(lambda: print(line))  # HIT ruff:B023
    n += 1
