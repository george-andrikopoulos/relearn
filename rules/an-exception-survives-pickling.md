+++
tag = "R:an-exception-survives-pickling"
title = "An exception with its own constructor passes the same arguments to super().__init__"
error_class = "Giving an exception class a constructor whose parameters differ from what it hands to super().__init__, so that the exception cannot be rebuilt in another process, and a failed job breaks the whole pool or waits for ever"
home = { kind = "domain", name = "python" }
created = "2026-12-23"
origin = "codified"
source = "Commits tornado 4fd1d483; airflow ab45296093; requests 3ff3ff21; sqlalchemy 2f4abe24d; urllib3 74bdf08, 97edbfa; paramiko 30f6f98, e1d09fe; aiohttp dd9db9a0; pydantic 03c7e0fb -- read 2026-12-23"
status = { kind = "partial", by = "lint:typed:exception-not-rebuilt + pack-test:lost_by_pickling", uncovered = "an argument that cannot be pickled, or that changes before super().__init__", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had fixed it, two of them twice. In requests one invalid JSON document in a worker broke the entire process pool. Reproduced on Python 3.12 and 3.14."
+++

`pickle` rebuilds an exception by calling the class with `self.args`, and `args` is what
`super().__init__` was given.

```python
class QuotaExceeded(Exception):
    def __init__(self, user, limit):
        super().__init__(f"{user} is over {limit}")   # args has one item, __init__ wants two
        self.user, self.limit = user, limit

class QuotaExceeded(Exception):
    def __init__(self, user, limit):
        super().__init__(user, limit)                 # the same arguments, in the same order
        self.user, self.limit = user, limit

    def __str__(self):
        return f"{self.user} is over {self.limit}"
```

Raised in a worker, the first one gives the parent `BrokenProcessPool`, and every later job on that pool
fails too. With `multiprocessing.Pool` the parent waits for ever. The real error is only on stderr.

* **Pass every constructor argument on, and build the text in `__str__`.**
* **An argument must be picklable itself.** With a lock or a socket among them `dumps` fails. Pass its name.
* **Take them by position.** A keyword-only parameter (`*, port`) cannot be filled from `args`.
* **With one parameter the mistake is silent**: the message is put into the message, `port out of range:
  port out of range: 7`.
* **If the signature must stay, write `__reduce__`**, and do it on the base class, for subclasses too.
* **This holds without a pool in sight.** A cache or a debugging tool pickles exceptions too, and
  `copy.copy(e)` fails with the same `TypeError`.
* **Turn on `B042` of flake8-bugbear.** ruff 0.17 does not have it.
* **Test it**: for each exception class, compare `pickle.loads(pickle.dumps(e))` with `e`: type, `str` and
  `vars`.

Failure-mode check: **does `type(e)(*e.args)` build the same exception?**

What an exception must carry is `[R:catch-only-what-you-can-handle]`.
