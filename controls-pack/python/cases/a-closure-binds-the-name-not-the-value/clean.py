import functools
from collections.abc import Callable

handlers: list[Callable[[], None]] = [functools.partial(print, i) for i in range(3)]
late: list[list[int]] = []
for i in range(3):
    late.append([x for x in range(9) if x > i])
    print(sorted(range(9), key=lambda x: x % (i + 1)), any(x > i for x in range(9)))
    for y in filter(lambda x: x > i, range(9)):
        print(y)
