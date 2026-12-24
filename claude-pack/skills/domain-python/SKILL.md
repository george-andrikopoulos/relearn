---
name: domain-python
description: "Engineering discipline for working in python. Covers: a bool passes as an int; a cached method keeps its instance; a cancelled await leaves shared state whole; a closure binds the name not the value; a copy is one level deep; a coroutine never blocks the loop; a datetime carries its zone; a default argument is evaluated once; a forked child has locks and no threads; a kept exception keeps its frames; a match ends in assert never; a string is a list of letters; a type hint is checked or it is a comment; a value type is frozen and validated; a with block owns the resource; an exception survives pickling; an iterator is consumed once; an operator returns notimplemented; catch only what you can handle; close an async generator with aclosing; every task has an owner; open names its encoding; subprocess run checks its exit; the gil is not a lock; truthiness is not presence"
---

# domain: python rules

## Refuse True where a number is meant [R:a-bool-passes-as-an-int]

> Partly held by lint:typed:true-passes-as-int + pack-test:true_taken_as_number where the controls pack is installed; a conversion such as int(True), and a parameter annotated as int that is handed True is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits redis-py a1788da; synapse a134e626e; pytest 8a9713a81; lancedb 413cdfc8 -- read 2026-12-23.

`bool` is a subclass of `int`, and `True` is 1 in every calculation.

```python
port = json.loads('{"port": true}')["port"]
isinstance(port, int) and 0 < port < 65536      # True
f"{port:d}"                                     # '1'

type(port) is int                               # False
```

* **Test `type(x) is int`** for a value from JSON, YAML or a caller. Or refuse `bool` first, if subclasses of
  `int` are welcome.
* **Ask before you convert.** `int(True)` and `operator.index(True)` both give 1.
* **Order a chain of checks with `bool` before `int`.** `match True: case int():` takes it too.
* **Remember numpy.** `np.bool_` is not a `bool`, so lancedb tests for it by name.
* **Do not mix them as keys.** `{1: "a", True: "b"}` is `{1: "b"}`.
* **In a parser library, look for the strict mode** and send it `true` once to see.
* **Put `True` into the test for every numeric field**, beside the text and the negative number.

Failure-mode check: **what does this field do with `true`?**

Parsing at the edge is `[R:parse-dont-validate]`.

## Do not put lru_cache on a method: the cache holds every instance [R:a-cached-method-keeps-its-instance]

> Partly held by lint:typed:cached-method + lint:typed:cache-holds-argument + lint:typed:endless-cache where the controls pack is installed; whether a key that comes from outside is short enough to keep is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits pytest 614f5394b; poetry dba8df11; pip 24f460085; django c88b304cc2 -- read 2026-12-23.

There is one cache, on the function, and `self` is part of each key. So the cache owns the instance.

```python
class Report:
    @lru_cache(maxsize=128)
    def total(self, column):       # after `del report` and a collection, the report is still alive
        return sum(row[column] for row in self.rows)

    @cached_property
    def total_of_first(self):      # stored on the instance, and freed with it
        return sum(row[0] for row in self.rows)
```

* **For a value without arguments, use `functools.cached_property`.** It is not computed again when the
  fields change, and a class with `__slots__` raises `TypeError` unless `__dict__` is one of them.
* **For a method with arguments, make the cache in `__init__`**: `self.total = lru_cache(128)(self._total)`.
  It dies with the instance, though only the cyclic collector frees that pair.
* **Or cache a module-level function** that takes the values it needs, not `self`.
* **`maxsize` is shared by all instances.** With `maxsize=2` and three objects in turn, each call missed.
* **`self` is compared with `==`.** Two equal instances share one answer, even if other fields differ.
* **Return something nobody can change.** Every caller gets the same object (`[R:a-copy-is-one-level-deep]`).
* **Check the length of a key from outside before the cached call**, not in it. `maxsize` counts entries,
  not bytes.
* **Turn on ruff's `B019`.** It finds `lru_cache` and `cache` on a method.

Failure-mode check: **when the last user of this object lets it go, what still holds it?**

## Cancellation can arrive at any await: leave shared state whole at each one [R:a-cancelled-await-leaves-shared-state-whole]

> Partly held by pack-test:cancel_at_each_await + lint:typed:cancel-reaches-shared-future + lint:typed:cancel-skips-the-undo where the controls pack is installed; a change of shared state with no undo, in a method that no test cancels at each await is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits aiohttp 5c75e63b, 9df7b2bc, 2f710a99, dea24897; cpython a3ea5d29f5, 49c43f7de0; celery 93b5ba0f; redis-py 30bd3cf, be1af1d -- read 2026-12-23; extended from commits redis-py 334cb3b; anyio 031412d, c7b992c; websockets 0ae899c, 8516801; psycopg bf06859d, 534e0cba, read 2026-12-23.

`task.cancel()`, a timeout and a failed sibling in a `TaskGroup` all raise `CancelledError` at the `await`
where the task is waiting. The code after it does not run.

```python
async def send(self, data):
    async with self._lock:
        chunk = await run(self._zip.compress, data)   # cancelled here: the compressor
        self._transport.write(chunk)                  # holds data that was never sent
```

* **Between two changes that belong together, do not `await`.** Compute first, then change everything
  at once.
* **If the steps cannot be split, run them in a task of their own, which also takes the lock**, and wait
  for it with `asyncio.shield`. The caller can go away, and the lock stays held until the work is done.
  Keep a reference to that task (`[R:every-task-has-an-owner]`). If the caller holds the lock instead, the
  cancel releases it while the shielded work still runs.
* **If you cannot finish, mark the object as broken** and close it. A connection whose state is unknown
  must not go back to the pool.
* **Cleanup awaits too, so it can be cancelled as well.** Under `asyncio.shield`, take the reference off
  the object first, then release. Without a shield, take it off only after the release succeeded. In
  redis-py a cancelled `aclose()` left the connection counted as in use for ever, and a cancelled
  `Lock.release()` had forgotten its token while the lock was still held on the server.
* **A task cancelled before its first step runs nothing at all**, not even its `finally`. What must be
  released has to be owned by somebody else until the task has started.
* **Give each waiter its own future.** When several tasks await one bare future, cancelling one task
  cancels it for all.
* **Undo in `finally` or `except BaseException`, then `raise`.** `except Exception` does not see
  `CancelledError`. Swallowing it breaks `timeout` and `TaskGroup`.
* **Report a cancelled job as cancelled.** Celery returned the success shape for a killed task, and the
  message was lost.
* **Test it**: cancel at each `await` in turn, then use the object again. `Task.cancel()` at the n-th
  suspension, on a fresh object for each n, does this in about thirty lines.

Failure-mode check, for each `await` in a method that changes `self`: **if it raised here, could the next
caller still use this object?**

The Rust form is `[R:a-dropped-future-stops-at-its-await]`.

## A closure captures a variable, not its value at the time it was made [R:a-closure-binds-the-name-not-the-value]

> Partly held by lint:ruff:B023 + lint:typed:late-binding where the controls pack is installed; a lambda that a function called from the loop makes from a shared, changing object is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits airflow af0a3770a6; poetry 113f9fa9 -- read 2026-12-23, for what was added that day.

Python closures are late-binding: a nested function looks its free variables up **when it
is called**, in the enclosing scope — and after the loop, the loop variable in that scope
holds only its final value.

```python
handlers = [lambda: print(i) for i in range(3)]
for h in handlers:
    h()                     # 2, 2, 2
```

Nothing raises. Registered button handlers all act on the last button; per-item retries all
retry the last item; tests that build cases in a loop all test one case and all pass.

Bind the value at creation time, explicitly:

* **`functools.partial(handle, item)`** — the clearest, and it carries the argument in its
  repr, so a debugger shows which item each callable holds.
* **A factory function**, `def make(item): return lambda: handle(item)` — a new scope per
  call, so each closure has its own variable.
* **A default argument**, `lambda item=item: handle(item)` — it works, but it adds a
  parameter a caller can override, and it reads as the mistake in
  `[R:a-default-argument-is-evaluated-once]`. Prefer the first two.

The capture is mechanical to find: ruff's `B023` (function uses loop variable) flags it at
the definition.

Failure-mode check, for every function defined inside a loop or comprehension: **when this
runs, which iteration's value will the name hold?** If the answer is "whichever ran last",
bind it now.

## Assignment shares and a copy is shallow: decide which one you mean [R:a-copy-is-one-level-deep]

> Partly held by lint:typed:mutates-argument + lint:typed:shallow-copy-of-nested + lint:typed:repeated-mutable where the controls pack is installed; a plain assignment that was taken for a copy, and a change made one function further down is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tornado 1c0b97a4; aiohttp 35c979be; redis-py 6edf0f8, 273f032 -- read 2026-12-23, for what was added that day.

Assignment never copies in Python; it binds another name to the same object. Every copy the
standard library offers by default — slicing, `list(x)`, `x.copy()`, `dict(x)`,
`copy.copy` — is **shallow**: a new outer container holding the same inner objects.

```python
grid = [[0] * 3] * 3       # one row, referenced three times
grid[0][0] = 1             # [[1, 0, 0], [1, 0, 0], [1, 0, 0]]

base = {"limits": {"max": 10}}
cfg = base.copy()
cfg["limits"]["max"] = 99  # base["limits"]["max"] is now 99 too
```

The type checker holds the first of these: annotate a parameter as `Sequence` or `Mapping`, and
`xs.sort()` or `cfg["a"] = 1` in the body is an error. No public linter
finds `[[0] * n] * m`.

Three disciplines, in order of preference:

* **Do not mutate what you were given.** A function that receives a list returns a new one —
  `sorted(xs)`, not `xs.sort()`; `[*xs, x]`, not `xs.append(x)`. The caller's data is the
  caller's. Where in-place mutation is the point, the name says so and the return is `None`,
  as the standard library's own in-place methods do, so nobody mistakes it for a function.
* **Make shared data immutable**, so the question has no wrong answer: `tuple` over `list`,
  `frozenset` over `set`, `types.MappingProxyType` for a read-only view of a dict, and frozen
  dataclasses for records (`[R:a-value-type-is-frozen-and-validated]`). An object nobody can
  change can be shared freely.
* **When an independent copy is genuinely needed, say how deep.** `copy.deepcopy` for nested
  data; a comprehension, `[[0] * n for _ in range(m)]`, for a grid. A deep copy is not free
  and not always right — it follows every reference, including ones to objects that must
  stay shared, such as a lock, a logger or a connection — so it is a decision, not a reflex.

Failure-mode check, for every value that crosses a function boundary or is "copied": **if
someone mutates an inner object through either name, who else sees the change?**

## A coroutine never makes a blocking call, and every coroutine is awaited [R:a-coroutine-never-blocks-the-loop]

> Partly held by lint:typed:blocks-the-loop + compiler:mypy:unused-coroutine + pack-test:lib.runtime_guards where the controls pack is installed; a long computation in a coroutine that no test runs is held by this instruction alone, and without the pack so is the whole rule.

An event loop is one thread taking turns. A coroutine gives up its turn only at an `await` on
something that actually suspends. Anything else it does — a `time.sleep(1)`, a synchronous
HTTP request, a synchronous driver's query, a parse of a large document — holds the loop for
its whole duration, and every other task waits: health checks miss, timeouts fire late, a
websocket stops answering pings.

```python
async def poll() -> None:
    time.sleep(5)              # every task on the loop stalls for 5 s
    await asyncio.sleep(5)     # suspends; the others run
```

* **Use the async form of every I/O library** — `asyncio.sleep`, an async HTTP client, an
  async database driver. A synchronous client inside `async def` is a blocking call however
  briefly it usually returns.
* **Push unavoidable blocking work off the loop**: `await asyncio.to_thread(fn, *args)`
  (3.9+) for blocking I/O; a process pool through `loop.run_in_executor` for CPU-bound work,
  because a thread does not escape the GIL (`[R:the-gil-is-not-a-lock]`).
* **Never start a loop from inside a coroutine.** `asyncio.run()` or
  `run_until_complete()` called from code already on a running loop raises; async is async
  all the way up (`[R:async-all-the-way]`).

Measure rather than infer: asyncio's debug mode (`PYTHONASYNCIODEBUG=1`) logs every callback
that holds the loop for longer than 100 ms, and ruff's `ASYNC` family flags the known blocking
calls inside `async def`. It does not see a blocking call one function further down, a synchronous
database or Redis client, or a long computation.

The second half is quieter still. `fetch(url)` without `await`, where `fetch` is
`async def`, returns a coroutine object and executes no line of its body. The only signal is
`RuntimeWarning: coroutine 'fetch' was never awaited`, printed when the object is collected —
after the fact and easy to lose in a log. Let the type checker catch it: mypy (`unused-coroutine`) and
pyright (`reportUnusedCoroutine`) both report it by default. mypy's `unused-awaitable`, which you
must enable, adds a dropped task or future.

**In tests, `-W error::RuntimeWarning` alone does not fail anything.** The warning comes while the object
is being destroyed, where an exception cannot be raised: Python prints it and exits 0, and pytest
passes. Set pytest's `filterwarnings = ["error"]`, which also turns its
`PytestUnraisableExceptionWarning` into a failure.

Failure-mode check, for every call inside a coroutine: **does this suspend, or does it hold
the loop until it returns — and is its result awaited?**

## An instant is an aware datetime in UTC, and naive datetimes never meet aware ones [R:a-datetime-carries-its-zone]

> Partly held by type:lib.instant.Instant + lint:ruff:TID251[datetime.datetime] + lint:typed:raw-datetime where the controls pack is installed; a naive value that a library or a database driver returns is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits celery ee90bed1, 2fa4aa28; airflow ae17954591, b2d1d8183d; redis-py 4ed8aba; tornado 88664396 -- read 2026-12-23, for what was added that day.

A naive `datetime` carries no time zone: it is a wall-clock reading with no statement of whose
wall. Python interprets it as **local time** wherever an interpretation is needed —
`.timestamp()`, `.astimezone()` — so its meaning depends on the machine it runs on.

```python
datetime.utcnow().timestamp()          # read as local time: wrong by the UTC offset
datetime.now(timezone.utc).timestamp() # aware: correct on every machine
```

`datetime.utcnow()` and `utcfromtimestamp()` are the trap by name. They return a naive value
holding UTC digits, which every later operation assumes is local; both are deprecated since
3.12 for that reason.

* **Instants are aware, and in UTC**: `datetime.now(timezone.utc)`,
  `datetime.fromtimestamp(ts, tz=timezone.utc)`. Store and transmit them in UTC, or as ISO 8601
  with an explicit offset.
* **Convert to a zone at the edge** — for display, or for a rule that is genuinely local, such
  as an opening time in a named city — with `zoneinfo.ZoneInfo` (3.9+). Do arithmetic in UTC:
  "one day later" across a daylight-saving change is 23 or 25 hours of local time, and which
  of the two was meant is a decision, not an accident of the representation. Python itself adds and
  subtracts wall-clock time when both values have the same `ZoneInfo`, so across that change the
  difference is an hour off the time that passed.
* **Ship the `tzdata` package** with a program that uses `ZoneInfo`. Windows has no zone database, and
  `ZoneInfo("Europe/London")` raises `ZoneInfoNotFoundError` there.
* **Run one test with `TZ` set to a zone that has an offset.** On a UTC machine, and in Britain in
  winter, `utcnow().timestamp()` is right. In New York it was wrong by 18,000 seconds.
* **Parse at the boundary into an aware value, or refuse.** A timestamp string with no offset
  is ambiguous; decide its zone once, attach it, and reject naive values past that point.
  Mixing the two kinds fails only where they meet — `<` raises `TypeError` — and that is often
  a branch tests never reach. `==` does not even fail: a naive and an aware value are never equal.
* **Durations are measured with `time.monotonic()`**, never by subtracting wall-clock
  readings, which jump when the clock is corrected.

ruff's `DTZ` family flags `now()`, `utcnow()`, `fromtimestamp()`, `strptime()`, a constructor without
`tzinfo` and `date.today()`. It says nothing about `fromisoformat()` on a string without an offset,
`combine()` or `.replace(tzinfo=None)`, so the check at the boundary stays yours.

Failure-mode check, for every datetime: **which zone is this in, and where does the value
itself say so?** If only a variable name or a comment says so, the value does not.

## A default argument is evaluated once, so it is never a mutable object or a call [R:a-default-argument-is-evaluated-once]

> Partly held by lint:ruff:B006 + lint:ruff:B008 + lint:typed:shared-default where the controls pack is installed; a default that is a named instance of a mutable class of your own is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits cpython 5a15e73789; starlette f934a65 -- read 2026-12-23, for what was added that day.

A default value is evaluated **once, when the `def` statement executes**, and stored on the
function. Every call that omits the argument receives that same object, so state leaks between
calls, between requests and between tests.

```python
def add_tag(tag, tags=[]):        # one list, created at import
    tags.append(tag)
    return tags

add_tag("a")   # ['a']
add_tag("b")   # ['a', 'b']  -- the first caller's state
```

* **Default to `None` and build the object in the body.** This covers a list, a dict, a set and any
  instance:

```python
def add_tag(tag: str, tags: list[str] | None = None) -> list[str]:
    tags = [] if tags is None else tags
    ...
```

* **Test it with `is None`, not truthiness.** `tags or []` replaces a caller's deliberately empty
  list with a fresh one, so a caller who passed a list to be filled gets back a different object.
* **Never call a function in a default.** `def log(msg, at=datetime.now())` stamps every record with
  the import time. `def f(cfg=load_config())` reads the configuration once, at import, before
  anything could have set it up. A default is a constant; if it is not a constant, it is not a
  default.
* **In a dataclass, write `field(default_factory=list)`.** Dataclasses refuse a default that cannot be
  hashed, such as a list, for exactly this reason. They accept an instance of an ordinary class,
  `cfg: Config = Config()`, and every object then shares it. ruff's `RUF009` finds that one.
* **Turn on ruff's `B006` and `B008`.** They catch a mutable default and a call in a default, at the
  definition. A linter holds this; attention does not.

Failure-mode check, for every default: **is this expression's value the same object on every call,
and is that what I meant?**

`None` here is not a sentinel in the `[R:no-sentinel-values]` sense: `| None` puts the absent case in
the type, and the type checker makes the body handle it. The truthiness half is
`[R:truthiness-is-not-presence]`.

## A forked child inherits locks and sockets but no threads: rebuild them, or do not fork [R:a-forked-child-has-locks-and-no-threads]

> Partly held by lint:ruff:TID251[os.fork] + lint:typed:start-method-not-named + pack-test:lib.runtime_guards where the controls pack is installed; a fork by a library, or with an open connection and no thread is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits redis-py 92371c8, e33e622; celery ef3237d2, 8ef663e8; trio a5bb531f; cpython 3a7df632c9; tornado 2535c7aa -- read 2026-12-23.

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

## Do not keep an exception after you have handled it: it holds every local on its traceback [R:a-kept-exception-keeps-its-frames]

> Partly held by lint:typed:exception-kept + lint:typed:shared-exception-raised + pack-test:frames_left_in_cycles where the controls pack is installed; an exception passed to a function that keeps it is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits redis-py 547efc3, 0fb05c7; aiohttp dfbf782b, 9d4e1161, af56a675; celery 4c7443d1; starlette 1a01a02 -- read 2026-12-23; extended from commits anyio f94ec6b, 163f10c, 7e13c49; pytest 4637f7cc2; cpython 13bea17666; trio 257e5ba7; psycopg b5361932, read 2026-12-23.

An exception holds its traceback, the traceback holds the frames, and a frame holds its local variables. If
one of those variables is the exception, that is a cycle, and only the cyclic collector can free it.

```python
error = None
for node in nodes:
    try:
        reply = node.ask()
        error = None           # answered: let the earlier error go
        break
    except ConnectionError as e:
        error = e              # `as e` is deleted at the end of the block; this name is not
if error is not None:
    try:
        raise error
    finally:
        del error              # the frame no longer refers to its own exception
```

* **Keep text, not the exception**, if you only want to report it: `traceback.format_exception(e)`,
  or `traceback.TracebackException.from_exception(e)`, which keeps no frame.
* **Clear the name on every way out**, also on the path where a later attempt succeeded.
* **Never raise one shared instance**, such as a constant `NOT_FOUND = HTTPException(404)`. Its traceback
  gets longer with each request: after 100 raises it had 200 entries and kept all 100 frames. Raise a new
  one each time.
* **A queue, a future or a connection that stores an error clears it on close.**
* **Drop it with `e.__traceback__ = None`** when the object must live on. Do the same for `e.__cause__` and
  `e.__context__`: each has a traceback of its own, and it still holds its frames.
* **Do not answer with `gc.collect()`.** The frames also hold sockets and request bodies until then.
* **Test it**: `gc.disable()`, cause the error, and check with a `weakref` that a local of that frame is
  gone.

Failure-mode check: **after this error is handled, which name still points at it?**

Which exceptions to catch is `[R:catch-only-what-you-can-handle]`.

## A closed set of states is an Enum or a Literal, and every branch over it ends in assert_never [R:a-match-ends-in-assert-never]

> Partly held by compiler:mypy:exhaustive-match + lint:typed:forgotten-case + lint:typed:string-state where the controls pack is installed; a lookup in a table with a default, and one comparison that stands alone is held by this instruction alone, and without the pack so is the whole rule.

Name the states as a type, then make the type checker prove that every branch over it
handles all of them.

```python
class Activation(Enum):
    START = auto()
    ENABLE = auto()
    DEPLOY_ONLY = auto()

def apply(a: Activation) -> None:
    match a:
        case Activation.START: ...
        case Activation.ENABLE: ...
        case Activation.DEPLOY_ONLY: ...
        case _:
            assert_never(a)
```

`typing.assert_never` (3.11; `typing_extensions` before) takes an argument of type `Never`.
When every member is handled, the checker has narrowed `a` to `Never` and the call
type-checks. Add a member to `Activation` and every `match` that does not handle it becomes a
**type error at the gate**, naming the function — the guarantee Rust's exhaustive `match` and
Java's sealed switch give (`[R:seal-the-alternatives]`). At runtime it raises, so a value that
slips past the checker fails loudly instead of taking an arbitrary branch; it is a function
call, not an `assert` statement, so `-O` does not remove it. Pyright can also report a
non-exhaustive `match` directly, with `reportMatchNotExhaustive`, and mypy with
`enable_error_code = ["exhaustive-match"]`. Neither is on under `mypy --strict` or in pyright's default.

* **`Enum` for states the program owns; `Literal["a", "b"]` for a closed set of strings at a
  boundary** — a JSON field, a CLI choice — which narrows the same way and costs nothing at
  runtime.
* **Never a bare `bool` for a named state** (`[R:make-illegal-states-unrepresentable]`):
  `push(force=True)` is a guess at the call site, `push(force=Force.YES)` is not, and a third
  option later is an addition rather than a redesign.
* **States carrying different data are a union of dataclasses** — `Pending | Running |
  Failed` — matched with class patterns and closed by the same `assert_never`. That is the
  Python spelling of an enum with payloads, and it is how "a stopped service has no age"
  stays unrepresentable instead of becoming an age of zero (`[R:no-sentinel-values]`).

The guarantee exists only while the checker runs in the gate
(`[R:a-type-hint-is-checked-or-it-is-a-comment]`); without it, `assert_never` is an error
discovered in production.

Failure-mode check: **if a member is added tomorrow, which functions fail to type-check — and
are they all of the ones that branch on it?**

## A function that wants several strings refuses a single string [R:a-string-is-a-list-of-letters]

> Partly held by type:lib.shapes.SequenceNotStr + lint:typed:bare-string-fits + lint:typed:string-passed-as-list where the controls pack is installed; a string given to a parameter with no annotation, or of a wider type, such as Iterable[object] is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits airflow b528a94154, 154e3c8cdf, 906ce986e9, 24d41b8909; django 84d7c93feb, f19284b85a; redis-py 0f3a2eb -- read 2026-12-23.

A `str` is a `Sequence[str]`. Its items are its letters. The type checker agrees, so nobody complains.

```python
def load(fields: Sequence[str]) -> set[str]:
    return set(fields)

load("chat_id")       # {'c', 'h', 'a', 't', '_', 'i', 'd'}, and mypy --strict is satisfied
load(("chat_id"))     # the same: without the comma it is not a tuple

def load(fields: list[str] | tuple[str, ...]) -> set[str]: ...    # now both calls are type errors
```

* **Write the parameter as `list[str] | tuple[str, ...]`**, or `Collection[Field]` with a type of your own
  for the item. `Sequence[str]` and `Iterable[str]` both accept a bare string.
  This also refuses a set, dictionary keys and a generator, so add what your callers really pass.
* **At a boundary, refuse it by name**: `if isinstance(fields, str): raise TypeError(...)`. Settings, URL
  parameters and class attributes are not type-checked.
* **Refuse, or wrap it as `[fields]`, but do it once, where the value comes in.** Airflow wrapped one of two
  such settings, and the other one was read letter by letter.
* **Never write `list(value)` on something that may be one string.** `list("ConnectionError")` is fifteen
  letters. redis-py put them in an `except`.
* **Most dangerous in an allow-list**, a list of extensions or a list of recipients.

Failure-mode check: **what does this function do if somebody forgets the brackets?**

The checker that holds the first point is `[R:a-type-hint-is-checked-or-it-is-a-comment]`.

## A type annotation is enforced by a strict checker in the gate, or it is a comment [R:a-type-hint-is-checked-or-it-is-a-comment]

> Partly held by compiler:mypy:no-untyped-def + compiler:mypy:return-value + lint:typed:any-trusted where the controls pack is installed; whether the gate runs the type checker over every file is held by this instruction alone, and without the pack so is the whole rule.

Python evaluates annotations and then ignores them. `def f(x: int) -> str` accepts anything
and returns anything. An annotation becomes a check only when a type checker reads it, and a
checker that does not run in the gate is a reader nobody consults
(`[R:guarantee-needs-a-reader]`).

So the discipline the Rust and Java sets get from their compilers is installed here:

* **A checker runs in the gate, in strict mode** — `mypy --strict`, or pyright with
  `typeCheckingMode = "strict"` — over the whole package, failing the build. Not only in an
  editor, where it is advice; in the gate that blocks the merge.
* **Unannotated means unchecked, and `Any` is contagious.** mypy does not check the body of
  an unannotated function by default, and an `Any` — from an untyped dependency, from
  `json.loads`, from a `# type: ignore` — switches checking off for everything that flows
  from it. Strict mode reports the unannotated functions; `warn_unused_ignores` keeps the
  ignores honest; narrowing at the boundary removes the `Any`.
* **External data is `Any` until parsed.** `json.loads`, `os.environ`, a request body, a CSV
  row: none of these is the type it is annotated as. Parse it at the boundary into a typed
  object and let the interior trust the type (`[R:parse-dont-validate]`,
  `[R:a-value-type-is-frozen-and-validated]`). `typing.cast()` is an assertion the checker
  accepts on your word; it is not a parse.

Under a gating checker, annotations are the closest this language comes to type-driven
design, and the constructs are worth using deliberately: `NewType` for domain identifiers —
it adds no wrapper object at runtime, the value is the underlying `str`, and the checker
still keeps two `NewType`s over `str` apart (`[R:newtype-liberally]`, without the cost
caveat `[R:a-wrapper-type-is-not-free-here]` needs in Java); `Literal` and `Enum` for closed
sets (`[R:a-match-ends-in-assert-never]`); `Final` for constants; `Protocol` for interfaces.

Failure-mode check, for every annotation relied on: **what fails the build if this
annotation is false?** If nothing does, it is documentation, and documentation drifts
(`[R:doc-currency]`).

## A value type is a frozen dataclass that validates in its constructor, with raise, never assert [R:a-value-type-is-frozen-and-validated]

> Partly held by lint:typed:dataclass-not-frozen + lint:typed:mutable-field-in-frozen + lint:ruff:S101 where the controls pack is installed; a dict or tuple used as a record, and a constructor that checks nothing is held by this instruction alone, and without the pack so is the whole rule.

Python cannot make fields private or construction exclusive, so
`[R:make-illegal-states-unrepresentable]` and `[R:parse-dont-validate]` are approximated with
the constructs that come closest — and the approximation is the default shape of a value,
not a careful exception.

```python
@dataclass(frozen=True, slots=True)
class Port:
    value: int

    def __post_init__(self) -> None:
        if not 1 <= self.value <= 65535:
            raise ValueError(f"port out of range: {self.value}")
```

* **Frozen.** `frozen=True` makes assignment after construction raise, so the check in
  `__post_init__` stays true for the object's life; a mutable dataclass validated at
  construction is valid until the first assignment. `slots=True` (3.10+) refuses attributes
  the class does not declare, so a misspelt field is an error rather than a new attribute.
* **Validate in the constructor, and raise.** `__post_init__`, or a classmethod named for the
  source (`Port.parse(s: str)`) when parsing is involved. **Never `assert`**: assertions are
  compiled out under `-O` and `PYTHONOPTIMIZE`, so validation written as `assert` holds in
  development and disappears in the deployment that matters. An `assert` states what the
  code believes is already true; it is not a check on input. ruff's `S101` finds them.
* **Frozen is one level deep.** A `list` field in a frozen class can still be changed, and it makes the
  instance unhashable. Use `tuple` and `frozenset` for the fields.
* **Equality and hashing are one decision.** Defining `__eq__` in a class silently sets
  `__hash__` to `None`, and a non-frozen `@dataclass` does the same, so instances become
  unhashable. Frozen with `eq=True` generates a consistent `__hash__`. Do not reach for
  `unsafe_hash=True` on a mutable class: an object whose hash changes while it sits in a set
  is lost inside it, the failure `[R:equality-is-one-contract]` describes for Java. A type
  used as a key is frozen, or it is not used as a key.
* **A dict is not a record.** `{"host": ..., "port": ...}` has no type, accepts any key,
  misspells silently and validates nothing. Internally, a dataclass; at an external JSON
  boundary, a parse into one, or a pydantic model, which is the same discipline with a
  library carrying it. `TypedDict` types dicts you do not control; it does not model values
  you do.

`frozen` is enforced by `__setattr__`, and `object.__setattr__` defeats it. That is the
escape hatch for normalising a field inside `__post_init__`, and nowhere else.

Failure-mode check, for every domain value: **where is the one place an invalid instance is
refused, and does that place survive `python -O`?**

## A resource is acquired in a with statement, never left for the garbage collector to close [R:a-with-block-owns-the-resource]

> Partly held by lint:typed:resource-without-with + lint:typed:acquired-outside-with + lint:typed:resource-across-yield where the controls pack is installed; a class of your own that has close() and no __exit__ is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits psycopg b5361932 -- read 2026-12-23, for what was added that day.

Acquire every resource in a `with` header. The context manager's `__exit__` runs on every
exit — return, exception, `break` — and that is the only release Python promises promptly.

```python
with open(path, encoding="utf-8") as f, lock:
    data = f.read()
```

The habit to refuse is leaning on CPython's reference counting. `open(path).read()` usually
closes the file at once on CPython, because the refcount drops to zero. "Usually" excludes a
traceback that keeps the frame alive, a reference cycle, every other implementation, and the
`ResourceWarning: unclosed file` that a test run with warnings as errors turns into a
failure. It is a behaviour of an implementation, not a guarantee of the language.

Three cases where a plain `with` is not enough and the discipline still applies:

* **A resource whose lifetime is an object's**, not a block — a client, a pool. The owning
  class implements `__enter__`/`__exit__`, or is built with `contextlib.contextmanager`, and
  the discipline moves up a level: the caller holds *it* in a `with`. `__del__` is not a
  substitute; it runs late or never, and an exception inside it is printed and discarded.
* **A variable number of resources** — open N files. `contextlib.ExitStack` registers each as
  it is acquired and releases all of them, in reverse, if a later acquisition fails.
* **A generator that holds a resource across `yield`.** Its `finally` runs only when the
  generator is exhausted, closed or collected, so a consumer that stops early leaves the
  resource open until then. Close the generator explicitly (`contextlib.closing`), or
  move the resource's `with` out so it encloses the whole iteration instead of living inside
  the generator. An async generator is closed even later:
  `[R:close-an-async-generator-with-aclosing]`.

ruff's `SIM115` flags an `open` outside `with`, but not a socket, a `TemporaryDirectory` or
`lock.acquire()`. `ResourceWarning` finds the first two in a test run, if pytest has
`filterwarnings = ["error"]`.
`-W error::ResourceWarning` alone prints the warning and passes.

Failure-mode check, for every resource: **if the next line raises, which construct releases
this?** If the answer is the garbage collector, nothing does on a schedule anyone controls.

## An exception with its own constructor passes the same arguments to super().__init__ [R:an-exception-survives-pickling]

> Partly held by lint:typed:exception-not-rebuilt + pack-test:lost_by_pickling where the controls pack is installed; an argument that cannot be pickled, or that changes before super().__init__ is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tornado 4fd1d483; airflow ab45296093; requests 3ff3ff21; sqlalchemy 2f4abe24d; urllib3 74bdf08, 97edbfa; paramiko 30f6f98, e1d09fe; aiohttp dd9db9a0; pydantic 03c7e0fb -- read 2026-12-23.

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

## An iterator yields its items once, and a second pass silently sees nothing [R:an-iterator-is-consumed-once]

> Partly held by lint:typed:iterator-read-twice + lint:ruff:B031 where the controls pack is installed; an iterator kept in an attribute and read by two methods is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits sqlalchemy a1a59d3a0 -- read 2026-12-23, for what was added that day.

An *iterable* can be iterated many times; an *iterator* once. A `list` is an iterable. A
generator, `map`, `filter`, `zip`, `enumerate`, `reversed`, a `csv.reader` and an open file
are iterators: each item is produced once and gone, and a second loop over an exhausted
iterator is **an empty loop, not an error**.

```python
rows = (parse(line) for line in f)
if not all(r.valid for r in rows):     # consumes rows, all of them if all are valid
    raise BadInput
total = sum(r.amount for r in rows)    # sums what is left: 0
```

`all()` over an empty iterator is `True`, `sum()` is `0`, and a `for` loop runs zero times.
Every one of those is a confident answer.

* **The signature states the number of passes.** `Iterable[T]` is a promise to iterate
  once. A body that iterates twice asks for `Sequence[T]` (or `Collection[T]`), and then a
  caller passing a generator is a type error at the gate instead of a silent empty pass
  (`[R:a-type-hint-is-checked-or-it-is-a-comment]`). Inside, `items = list(items)` is the
  honest conversion when the function must accept any iterable.
* **Never peek by consuming.** `next(it)` to test for emptiness removes the first item.
  Materialise, or use `itertools.tee` — which buffers everything one branch is ahead of the
  other, so it is no cheaper than a list when one branch runs to the end first.
* **A generator is the right shape for one streaming pass** over data too large to hold.
  That is the reason to keep it, and the reason to keep its consumer to one loop.

Failure-mode check, for every iterable a function receives or builds: **how many times is
this iterated, and what does the second pass see?**

## Return NotImplemented for a type the operator does not know [R:an-operator-returns-notimplemented]

> Partly held by lint:typed:operator-answers-for-stranger + lint:typed:operator-reads-a-stranger + pack-test:answers_for_strangers where the controls pack is installed; an operator that converts the other operand instead of asking for its type, in a class that no test passes is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits pydantic 31edf22f, a187a654; scrapy 983e6c11; django a2f8a4a6f9; rpds f378d24 -- read 2026-12-23.

`NotImplemented` means "ask the other one". Python then tries the reflected method, and only after that
gives up: `==` becomes `False` and `<` raises `TypeError`.

```python
def __eq__(self, other):
    if not isinstance(other, Money):
        return NotImplemented            # not False, and not raise NotImplementedError
    return self.value == other.value
```

With `return False` there, `Money(1) == ANY` was `False` and `ANY == Money(1)` was `True`, with `ANY` from
`unittest.mock`. In `__lt__` and `__gt__` it made `Money(1) < 3` and `Money(1) > 3` both `False`, where a
`TypeError` should have named the mistake.

* **Do it in every operator with two operands**: comparison, arithmetic, `|`, and `__iadd__`.
* **Do not raise `NotImplementedError`.** `Raises() in [1]` then failed, though `in` only asks a question.
* **Return it, do not test it.** `bool(NotImplemented)` is a `TypeError` in 3.14 and was true with a warning
  in 3.12. So `not self.__eq__(other)` is wrong. Write `not self == other`, or leave `__ne__` out.
* **With `__eq__`, define `__hash__` too** or the object cannot be hashed. A frozen dataclass writes both
  (`[R:a-value-type-is-frozen-and-validated]`).
* **Test both orders**: `a == b` and `b == a`, with a foreign type and with `ANY`.

Failure-mode check: **what does this operator return for a type that did not exist when it was written?**

## Catch the exception you can handle, keep its cause, and never swallow the rest [R:catch-only-what-you-can-handle]

> Partly held by lint:ruff:BLE001 + lint:ruff:S110 + lint:typed:own-bug-caught where the controls pack is installed; a named exception that the handler turns into a wrong answer is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits anyio 003e5d6; celery 9258b0bb; psycopg bf06859d, 534e0cba; cpython 59cba59b15 -- read 2026-12-23, for what was added that day.

A handler is a claim: **I know what this failure means and what to do instead.**

* **Catch exactly the exceptions for which that claim is true**, around the smallest block that can
  raise them.
* **Never write a bare `except:` or `except BaseException:`** outside the outermost frame of a
  program. They catch `KeyboardInterrupt`, `SystemExit` and, since 3.8, `asyncio.CancelledError`. A
  handler meant for a network error then makes the process ignore Ctrl-C and turns a cancelled task into
  one that keeps running. If cleanup is the point, `finally` or a `with` block does it without catching
  anything.
* **Keep `except Exception` for a boundary**: a request handler, a worker loop, a plugin call. The
  policy there is "record it and keep serving", and it records the traceback (`logger.exception`), not
  only a message. Inside library code it reports every bug in the `try` block as the failure it was
  meant for: an `AttributeError` from a typo becomes "service unavailable".
* **Give a reason beside `except ...: pass`.** It is a decision to lose information. Usually the
  honest form is `contextlib.suppress(FileNotFoundError)`: narrow, and named.
* **Translate with `raise New(...) from err`.** The traceback then reads "The above exception was the
  direct cause". Without `from`, Python still chains, but labels it "During handling of the above
  exception, another exception occurred", which reads as a second bug. Use `from None` only to hide the
  cause on purpose, at a public boundary.
* **Raise a type that names the failure**, not a bare `Exception` or `ValueError` whose message is the
  only description. A package defines one base exception and a subclass per condition a caller can act
  on, with the values as attributes, so a handler matches on type and reads fields instead of parsing a
  message. Pass the values to `super().__init__` by position, `PortOutOfRange(70000)`: a keyword-only
  parameter breaks a process pool (`[R:an-exception-survives-pickling]`).
* **Look up first, call afterwards.** `try: obj.send(x)` with `except AttributeError` also catches an
  `AttributeError` from inside `send`. Get the method inside the `try` and call it after. anyio and Celery
  each hid a real bug this way.
* **Turn on ruff's `E722`, `BLE001`, `S110` and `B904`.** They catch a bare `except`, a blind `except
  Exception`, `try`-`except`-`pass`, and a raise without `from` inside `except`.

Failure-mode check, for every handler: **what does this `except` actually catch, bugs inside its `try`
block included, and what does the program do instead for each?**

Naming the failure is `[R:exceptions-name-what-failed]` in Java and `[R:errors-name-what-failed]` in Rust.

## Leaving an async for early does not close the generator: hold it in aclosing [R:close-an-async-generator-with-aclosing]

> Partly held by lint:typed:async-generator-left-open + lint:typed:async-generator-hidden + pack-test:lib.runtime_guards where the controls pack is installed; a generator that a library returns under the type AsyncIterator is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits django 9e06baf2e4; starlette ff5b4df; redis-py 4058635; psycopg b5361932 -- read 2026-12-23.

`async for` never calls `aclose()`. When you leave the loop early, the event loop closes the generator
later, in a task of its own.

```python
async def rows(conn):
    try:
        for row in ("a", "b"):
            yield row
    finally:
        await release(conn)

async for row in rows(conn):                  # `return` here: the caller goes on,
    return row                                # and release() has not run yet

async with aclosing(rows(conn)) as it:        # contextlib, Python 3.10
    async for row in it:
        return row                            # release() has finished before the caller goes on
```

* **Put `aclosing` around every async generator you do not read to the end.** An exception in the loop body
  is also an early exit.
* **Do the same at each level.** Closing an outer generator does not close the one it reads with a plain
  `async for`. That one is again closed later.
* **Give the generator to the caller as a context manager** (`@asynccontextmanager`) where it owns a
  connection. Then nobody can forget.
* **Do not `yield` inside `asyncio.timeout()` or a `TaskGroup` in a generator.** The timeout cancels the
  consumer's own `await`, which ends in `CancelledError`, not `TimeoutError`. A `TaskGroup` ends with an
  error even under `aclosing`. ruff reports both as `ASYNC119`, which needs `preview = true`.
* **If the source may be any async iterable, test for `aclose` first**, as Django's `maybe_aclosing` does.
* **Annotate the return as `AsyncGenerator`**, not `AsyncIterator`: only the first has `aclose`, so a type
  checker accepts it in `aclosing`.
* **A plain generator with a `finally` needs `contextlib.closing`** if an exception can leave the loop. The
  traceback keeps the generator alive.
* **Test it**: leave the loop after the first item, and assert on the next line that the resource is back.

Failure-mode check: **if this loop ends after its first item, which line closes the generator?**

The general form is `[R:a-with-block-owns-the-resource]`. Why the traceback holds it is
`[R:a-kept-exception-keeps-its-frames]`.

## Every task and thread has an owner that holds a reference and awaits its outcome [R:every-task-has-an-owner]

> Partly held by lint:typed:task-without-owner + lint:typed:result-may-be-unread + lint:ruff:TID251[asyncio.create_task] where the controls pack is installed; a task or a future that a library starts is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tornado bffed1aa; redis-py 56b254e; uvicorn 83303ff -- read 2026-12-23, for what was added that day.

A task nobody holds is a task nobody can cancel, wait for, or hear fail. The event loop keeps
only weak references to tasks, so a task whose result is not saved can disappear
mid-execution; and an exception in a task is delivered only to whoever awaits it.

```python
asyncio.create_task(send_metrics())       # may be collected; its error is lost

async with asyncio.TaskGroup() as tg:     # 3.11+
    tg.create_task(send_metrics())
    tg.create_task(refresh_cache())
# both have finished here; if one failed, the other was cancelled and the error raised
```

* **Structured concurrency is the default**: `asyncio.TaskGroup`, or a nursery in `anyio` or
  `trio`. Child tasks cannot outlive the block, a failure in one cancels its siblings, and the
  errors arrive as an `ExceptionGroup` the caller handles with `except*`. The owner of every
  task is the block, visibly.
* **A genuinely long-lived background task belongs to an object with a lifecycle** — a
  service with `start()` and `stop()` — that keeps its tasks in a set, discards each on
  completion with `add_done_callback`, reads each one's exception there, and cancels and
  awaits the rest on shutdown.
* **`asyncio.gather` is not an owner.** Without `return_exceptions=True` it propagates the
  first failure and leaves the other awaitables running with nobody waiting for them; with
  it, failures arrive as values that must be checked as values. `TaskGroup` has neither
  problem.
* **Threads get the same owner**: a `ThreadPoolExecutor` in a `with` block whose futures are
  collected, rather than `Thread(...).start()` and a hope. A future's exception is raised only
  by `result()`; a future nobody collects fails silently.

ruff's `RUF006` flags a `create_task` whose result is discarded, and one bound to a name that is never
used. It does not see `loop.create_task`, a thread or an executor future. mypy's
`unused-awaitable` finds the dropped task by its type, so also through a helper that returns one.

Failure-mode check, for every task or thread started: **who awaits this, who cancels it on
shutdown, and where does its exception go?**

## Every text read and write names its encoding [R:open-names-its-encoding]

> Partly held by lint:typed:text-without-encoding + lint:ruff:PLW1514 where the controls pack is installed; a text file that a library opens for you is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits black eedfc38; flask 33145c36; pip dc9efc856 -- read 2026-12-23, for what was added that day.

Text I/O without an `encoding` argument uses the locale's preferred encoding. On Linux and
macOS that is almost always UTF-8, which is why the omission passes every test on a Mac and
on a Linux CI runner. On Windows it is usually a legacy code page — cp1252 in Western locales
— so the same code reads a UTF-8 file containing `é` or `—` as two or three wrong characters,
or raises `UnicodeDecodeError` on a byte the code page does not map.

The silent case is the expensive one: cp1252 maps almost every byte, so a UTF-8 file often
decodes **without error** into mojibake, which the program processes and writes back,
corrupting the file it was only asked to read.

* **Name it every time**: `open(p, encoding="utf-8")`, `p.read_text(encoding="utf-8")`,
  `subprocess.run(..., text=True, encoding="utf-8")` when the child is known to write UTF-8.
  When the locale is genuinely wanted — output for a user's console — say so with
  `encoding="locale"` (3.10+), which states the decision instead of inheriting it.
* **Bytes stay bytes until a decision is made.** Read in binary when the encoding is unknown
  or the data is not text, and decode at the boundary with an explicit codec and an explicit
  `errors=` policy. `errors="ignore"` deletes data; prefer `"strict"` and handle the failure,
  or `"replace"` where the loss is acceptable and visible.
* **CSV is text with its own line handling**: `open(p, newline="", encoding="utf-8")`. A UTF-8
  file saved by a spreadsheet often starts with a byte-order mark; `encoding="utf-8-sig"`
  reads it with or without one.

PEP 597 (3.10) added `EncodingWarning`, enabled with `-X warn_default_encoding`, which reports
every call that relies on the default, `subprocess` with `text=True` included; turn it on in the test
run. ruff's `PLW1514` flags `open`, `Path.read_text`, `TextIOWrapper` and `NamedTemporaryFile` without
`encoding`. It is a preview rule: without `preview = true` ruff prints a warning, checks nothing and
exits 0. It does not look at `subprocess`.

Python 3.15 made UTF-8 the default (PEP 686). On the same Windows machine, the same line read `é` as two
wrong characters on 3.14 and as `é` on 3.15. An argument whose meaning changes with the interpreter
version is one to write down.

This is `[R:xplat-fixtures]` at the level of an API call: the bug lives exactly where the
platforms differ, and a suite that runs on one platform cannot see it.

Failure-mode check, for every text read or write: **what does this line do on a Windows
machine with a cp1252 locale, given a file containing one non-ASCII character?**

## A subprocess is run from an argument list, and its exit status is checked [R:subprocess-run-checks-its-exit]

> Partly held by lint:ruff:TID251[subprocess] + lint:typed:raw-child + type:lib.child.run where the controls pack is installed; a child process that a library starts is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits poetry e92de61e -- read 2026-12-23, for what was added that day.

`subprocess.run` reports a failure by **returning**. Without `check=True` a non-zero exit
status is a field on the result that nobody reads, and the program carries on with empty
output as if the command had succeeded — the verdict lost in transit that
`[R:verdict-survives-the-channel]` describes, built into the standard library's default.

```python
subprocess.run(["git", "push"])                 # a failed push is ignored
subprocess.run(["git", "push"], check=True)     # raises CalledProcessError
out = subprocess.run(cmd, check=True, capture_output=True,
                     text=True, encoding="utf-8").stdout
```

* **`check=True` on every call**, or an explicit `returncode` test on the very next line when a
  non-zero status is an expected answer — `grep` exits 1 for "no match". The exception carries
  the command, the status and, when captured, the output; handle it where the program knows
  what the failure means (`[R:catch-only-what-you-can-handle]`).
* **Pass a list, not a string, and no `shell=True`.** With a list, each element is one
  argument and nothing is interpreted. A string with `shell=True` hands the line to a shell,
  so a path containing a space becomes two arguments and one containing `;` or `$(...)`
  executes. When a pipeline is genuinely needed, connect the processes in Python, or quote
  with `shlex.quote` — knowing that it quotes for POSIX shells and not for `cmd.exe`.
* **Set a `timeout`** on anything that can hang — a network command, a tool waiting for input
  that will never come — and pass `stdin=subprocess.DEVNULL` to a child that should not read.
  The timeout kills one process: what a shell had started runs on
  (`[R:a-stopped-command-takes-its-children]`).
* **Name the interpreter deliberately.** Run Python with `sys.executable`, never `"python"`,
  which is whichever interpreter `PATH` finds first; for any other tool, `shutil.which` makes
  the resolution explicit and testable.

ruff's `PLW1510` (`subprocess.run` without `check`) and `S602`, `S604`, `S605` (a shell, `os.system`
included) hold the mechanical half. `PLW1510` looks at `run` only: a `subprocess.call` or a `Popen.wait()`
whose status nobody reads passes. Use `run` or `check_call`. `S603` reports every call whose arguments
are not literals, so it marks a place to read, not a mistake.

Failure-mode check, for every external command: **if this exits non-zero, which line notices —
and what does a filename with a space do to it?**

## The GIL serialises bytecode, not your invariants: shared state still needs a lock [R:the-gil-is-not-a-lock]

> Partly held by type:lib.guarded.Guarded + lint:typed:written-without-its-lock + pack-test:lost_updates where the controls pack is installed; shared state in a class with no lock at all, a check then an act on a dict, and threads used for CPU work is held by this instruction alone, and without the pack so is the whole rule.

The GIL guarantees that one thread executes Python bytecode at a time. It does not guarantee
that **your** operation runs without another thread's in the middle of it. Since 3.10, CPython
switches threads at calls and at the jump back of a loop, so any call between the read and the
write is a place to lose an update.

```python
total = total + price(item)   # read, call, write: another thread can run during the call
if key not in cache:          # check
    cache[key] = build(key)   # act: two threads both build, and one result is lost
```

* **Every read-modify-write or check-then-act on shared state happens under a
  `threading.Lock`**, held in a `with` block that covers the whole invariant — both fields,
  the check and the act. That single operations on built-in containers happen to be atomic in
  CPython (`list.append`, `d[k] = v`) is an implementation detail, not a contract, and it
  covers one operation, never a sequence of them.
* **Prefer not sharing.** A `queue.Queue` between threads, or work handed to an executor that
  returns results, leaves no shared mutable state to protect; one owner per piece of state
  needs no lock at all.
* **Threads do not parallelise CPU-bound Python.** They overlap I/O, because blocking I/O
  releases the GIL. For CPU-bound work use processes (`ProcessPoolExecutor`), or move the loop
  into code that releases the GIL, such as NumPy or a native extension. Measure before
  claiming a speed-up: a threaded CPU-bound version can be slower than the serial one, from
  contention on the GIL itself.
* **A passing test proves nothing on a build with the GIL.** Eight threads that each ran
  `counter += 1` 300,000 times lost nothing on 3.12, 3.14 and 3.15, and a million updates on 3.14t.
  With a call in the middle, the first three lost between 77,000 and 308,000.
  Run the threaded tests on a free-threaded build.

The free-threaded build (PEP 703, `python3.13t` onwards) has no GIL. Code that was correct
only because of it — the unlocked counter that never lost an update — becomes
visibly wrong there. Write as if the GIL did not exist, and the question has one answer on
both builds.

Failure-mode check, for every piece of state two threads can reach: **which lock covers the
whole invariant, and what happens if the switch comes between these two lines?**

## Test for None with `is None`, never by truthiness, and use `is` for nothing but singletons [R:truthiness-is-not-presence]

> Partly held by lint:typed:truth-of-optional + lint:typed:truth-of-unknown + lint:typed:is-on-value where the controls pack is installed; a type without None, where zero or the empty value was made to mean absent is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits celery 1ea3d4f6; poetry 1c61afe3, e6f1ded9; redis-py 5294559; airflow 37ab48778c; pandas 52f50f0578 -- read 2026-12-23, for what was added that day.

Truthiness answers **is this empty or zero?**, and Python lets it stand in for **is this
present?** Those are the same question only when no empty or zero value is legitimate —
and the code that relies on it rarely checks.

```python
def ship(qty: int | None = None) -> None:
    qty = qty or DEFAULT_QTY      # ship(qty=0) ships the default quantity
```

* **Presence is tested with `is None` / `is not None`**, always, where the type is
  `T | None`. The type checker narrows on it and no reader can misread it.
* **Emptiness is tested by truthiness only where the type cannot be `None`** and emptiness
  is genuinely the question — `if not items:` on a `list[Item]`. There it is the idiom, and
  correct.
* **`x or default` is a falsiness fallback, not a `None` fallback.** Write
  `default if x is None else x`.

Settings suffer most, because zero and `False` are what a careful user writes. Celery polled for ever on
`timeout=0`, Poetry ignored `verify=False`, Airflow ignored `retries=0`, and redis-py dropped a search
radius of zero. No linter finds this. A property test does: for every value of the type, what the caller gave
is what is used.

`is` compares identity. Use it for singletons — `None`, `Ellipsis`, `NotImplemented` — and
for enum members, and for nothing else. `x is 256` is true on CPython and `x is 257` was
false up to 3.14 and true on 3.15, because small integers are cached and the
cache grew; string identity depends on interning. The answer
changes with the value and the implementation, which is the worst kind of correct in
testing — `[R:identity-is-not-equality-for-boxes]` is the same hazard in Java. ruff's
`F632` flags `is` against a literal, and the interpreter itself warns since 3.8.

This is `[R:no-sentinel-values]` at the level of the language: `None` is the one value whose
meaning is *absent*, and `is None` is the one test that means only that.

Failure-mode check, for every condition on a value that may be absent: **can this value be
0, empty or False legitimately — and if it is, which branch runs?**

<!-- relearn:generated v0.9.0 sha256=c0f25b0d4222018edaca1912ce6657beb601560b0854de1bd83f20c77badedad rules=R:a-bool-passes-as-an-int,R:a-cached-method-keeps-its-instance,R:a-cancelled-await-leaves-shared-state-whole,R:a-closure-binds-the-name-not-the-value,R:a-copy-is-one-level-deep,R:a-coroutine-never-blocks-the-loop,R:a-datetime-carries-its-zone,R:a-default-argument-is-evaluated-once,R:a-forked-child-has-locks-and-no-threads,R:a-kept-exception-keeps-its-frames,R:a-match-ends-in-assert-never,R:a-string-is-a-list-of-letters,R:a-type-hint-is-checked-or-it-is-a-comment,R:a-value-type-is-frozen-and-validated,R:a-with-block-owns-the-resource,R:an-exception-survives-pickling,R:an-iterator-is-consumed-once,R:an-operator-returns-notimplemented,R:catch-only-what-you-can-handle,R:close-an-async-generator-with-aclosing,R:every-task-has-an-owner,R:open-names-its-encoding,R:subprocess-run-checks-its-exit,R:the-gil-is-not-a-lock,R:truthiness-is-not-presence -- DO NOT EDIT; regenerate with `relearn build` -->
