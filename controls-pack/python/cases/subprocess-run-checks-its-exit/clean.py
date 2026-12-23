import sys

from lib.child import ChildFailed, expect, run

print(run([sys.executable, "-V"], timeout=9))
found = expect(["grep", "x", "file"], codes=frozenset({0, 1}), timeout=9).code == 0
try:
    run(["git", "push"], timeout=60)
except ChildFailed as failure:
    print(failure.code)
