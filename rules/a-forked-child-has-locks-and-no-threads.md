+++
tag = "R:a-forked-child-has-locks-and-no-threads"
title = "A forked child inherits locks and sockets but no threads: rebuild them, or do not fork"
error_class = "Calling os.fork, or using the fork start method, in a process that has threads, open connections or a pool, so that the child waits for a lock nobody will release, or reads a reply meant for its parent"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits redis-py 92371c8, e33e622; celery ef3237d2, 8ef663e8; trio a5bb531f; cpython 3a7df632c9; tornado 2535c7aa -- read 2026-12-23"
status = { kind = "partial", by = "lint:ruff:TID251[os.fork] + lint:typed:start-method-not-named + pack-test:lib.runtime_guards", uncovered = "a fork by a library, or with an open connection and no thread", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. In redis-py the child used the cache and the socket it shared with its parent, and took replies the parent was waiting for. Reproduced on Linux with Python 3.12, 3.14 and 3.15."
+++

`fork` copies the memory and the file descriptors, and only the thread that called it.

```python
lock = threading.Lock()              # another thread holds it at the moment of the fork
if os.fork() == 0:
    lock.acquire()                   # waits for ever: its owner does not exist in this process

def fresh_lock():
    global lock
    lock = threading.Lock()

os.register_at_fork(after_in_child=fresh_lock)
```

* **Do not fork a process that has threads.** Name the start method:
  `multiprocessing.get_context("spawn")` or `"forkserver"`. On Linux the default was `fork` until 3.13 and
  is `forkserver` since 3.14, so the same program behaves differently on the two.
* **Those two start a new interpreter.** The function and its arguments must be picklable, so no `lambda`, and
  the start belongs under `if __name__ == "__main__":`.
* **Open connections and start threads after the fork**, in the worker's own start hook. Two processes on
  one socket each get a part of the replies.
* **Do not open them at import.** Tornado built an SSL context at import, and on macOS that started threads.
* **A library that keeps a pool, a lock or an idle thread resets it** with `os.register_at_fork`, or
  compares `os.getpid()` before each use.
* **Throw away in the child what describes the parent's connection**: a cache, a counter, a pending reply.
* **Refuse such a fork with an audit hook**: `sys.addaudithook`, and raise on the event `os.fork` when
  `threading.active_count() > 1`. It stops the fork before it happens, also inside `multiprocessing`.
* **Do not count on `-W error`.** Since 3.12 such a fork gives a `DeprecationWarning`. Turned into an error,
  it was raised on 3.15 only. On 3.12 and 3.14 it was dropped, and the fork went ahead in silence.

Failure-mode check: **at the moment of the fork, which locks can another thread hold, and which sockets are
open?**

A lock that a thread waits for is `[R:the-gil-is-not-a-lock]`. An extension module with threads of its own is
`[R:a-rust-thread-pool-does-not-survive-a-fork]`.
