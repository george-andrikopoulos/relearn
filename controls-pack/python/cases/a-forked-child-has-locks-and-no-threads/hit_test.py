import os
import sys
import threading


def test_fork_with_a_thread() -> None:
    """fork with threads running"""
    done = threading.Event()
    other = threading.Thread(target=done.wait)
    other.start()
    try:
        if sys.platform == "win32":
            sys.audit("os.fork")  # Windows has no fork: raise the event that fork raises
        elif os.fork() == 0:
            os._exit(0)
    except RuntimeError:
        pass  # swallowed, and the test still fails
    finally:
        done.set()
        other.join()
