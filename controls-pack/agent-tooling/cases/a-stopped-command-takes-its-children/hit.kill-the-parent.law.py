# want: test_a_stop_reaches_the_grandchild
from held import *
@contextlib.contextmanager
def group(words):
    child = subprocess.Popen(words, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        yield child
    finally:
        child.kill()
        child.wait()
