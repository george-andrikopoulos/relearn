---
name: domain-python
description: "Engineering discipline for working in python. Covers: a cancelled await leaves shared state whole; a closure binds the name not the value; a copy is one level deep; a coroutine never blocks the loop; a datetime carries its zone; a default argument is evaluated once; a match ends in assert never; a type hint is checked or it is a comment; a value type is frozen and validated; a with block owns the resource; an iterator is consumed once; catch only what you can handle; every task has an owner; open names its encoding; subprocess run checks its exit; the gil is not a lock; truthiness is not presence"
---

# domain: python rules

## Cancellation can arrive at any await: leave shared state whole at each one [R:a-cancelled-await-leaves-shared-state-whole]

> Written down from Commits aiohttp 5c75e63b, 9df7b2bc, 2f710a99, dea24897; cpython a3ea5d29f5, 49c43f7de0; celery 93b5ba0f; redis-py 30bd3cf, be1af1d -- read 2026-12-23.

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
* **If the steps cannot be split, run them in a task of their own** and wait with `asyncio.shield`.
  Keep a reference to that task (`[R:every-task-has-an-owner]`), and wait for it again after a
  cancel before the next caller starts.
* **If you cannot finish, mark the object as broken** and close it. A connection whose state is unknown
  must not go back to the pool.
* **Cleanup awaits too, so it can be cancelled as well.** Take the reference off the object first, then
  release under `asyncio.shield`. In redis-py a cancelled `aclose()` left the connection counted as in use
  for ever.
* **Give each waiter its own future.** When several tasks await one bare future, cancelling one task
  cancels it for all.
* **Undo in `finally` or `except BaseException`, then `raise`.** `except Exception` does not see
  `CancelledError`. Swallowing it breaks `timeout` and `TaskGroup`.
* **Report a cancelled job as cancelled.** Celery returned the success shape for a killed task, and the
  message was lost.
* **Test it**: cancel at each `await` in turn, then use the object again.

Failure-mode check, for each `await` in a method that changes `self`: **if it raised here, could the next
caller still use this object?**

The Rust form is `[R:a-dropped-future-stops-at-its-await]`.

## A closure captures a variable, not its value at the time it was made [R:a-closure-binds-the-name-not-the-value]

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
calls inside `async def`.

The second half is quieter still. `fetch(url)` without `await`, where `fetch` is
`async def`, returns a coroutine object and executes no line of its body. The only signal is
`RuntimeWarning: coroutine 'fetch' was never awaited`, printed when the object is collected —
after the fact and easy to lose in a log. Make it a failure in tests
(`-W error::RuntimeWarning`), and let the checker catch the rest: pyright reports an unused
coroutine by default (`reportUnusedCoroutine`), and mypy does with its `unused-awaitable`
error code enabled.

Failure-mode check, for every call inside a coroutine: **does this suspend, or does it hold
the loop until it returns — and is its result awaited?**

## An instant is an aware datetime in UTC, and naive datetimes never meet aware ones [R:a-datetime-carries-its-zone]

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
  of the two was meant is a decision, not an accident of the representation.
* **Parse at the boundary into an aware value, or refuse.** A timestamp string with no offset
  is ambiguous; decide its zone once, attach it, and reject naive values past that point.
  Mixing the two kinds fails only where they meet — `<` raises `TypeError` — and that is often
  a branch tests never reach.
* **Durations are measured with `time.monotonic()`**, never by subtracting wall-clock
  readings, which jump when the clock is corrected.

ruff's `DTZ` family flags each call that produces a naive datetime.

Failure-mode check, for every datetime: **which zone is this in, and where does the value
itself say so?** If only a variable name or a comment says so, the value does not.

## A default argument is evaluated once, so it is never a mutable object or a call [R:a-default-argument-is-evaluated-once]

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
* **In a dataclass, write `field(default_factory=list)`.** Dataclasses refuse a bare list, dict or
  set default for exactly this reason.
* **Turn on ruff's `B006` and `B008`.** They catch a mutable default and a call in a default, at the
  definition. A linter holds this; attention does not.

Failure-mode check, for every default: **is this expression's value the same object on every call,
and is that what I meant?**

`None` here is not a sentinel in the `[R:no-sentinel-values]` sense: `| None` puts the absent case in
the type, and the type checker makes the body handle it. The truthiness half is
`[R:truthiness-is-not-presence]`.

## A closed set of states is an Enum or a Literal, and every branch over it ends in assert_never [R:a-match-ends-in-assert-never]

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
non-exhaustive `match` directly, with `reportMatchNotExhaustive`.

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

## A type annotation is enforced by a strict checker in the gate, or it is a comment [R:a-type-hint-is-checked-or-it-is-a-comment]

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
  the generator. Async generators and `async with` carry the same hazard.

Failure-mode check, for every resource: **if the next line raises, which construct releases
this?** If the answer is the garbage collector, nothing does on a schedule anyone controls.

## An iterator yields its items once, and a second pass silently sees nothing [R:an-iterator-is-consumed-once]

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

## Catch the exception you can handle, keep its cause, and never swallow the rest [R:catch-only-what-you-can-handle]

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
  on, with the values as attributes (`PortOutOfRange(port=70000)`), so a handler matches on type and
  reads fields instead of parsing a message.
* **Turn on ruff's `E722`, `BLE001`, `S110` and `B904`.** They catch a bare `except`, a blind `except
  Exception`, `try`-`except`-`pass`, and a raise without `from` inside `except`.

Failure-mode check, for every handler: **what does this `except` actually catch, bugs inside its `try`
block included, and what does the program do instead for each?**

Naming the failure is `[R:exceptions-name-what-failed]` in Java and `[R:errors-name-what-failed]` in Rust.

## Every task and thread has an owner that holds a reference and awaits its outcome [R:every-task-has-an-owner]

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

ruff's `RUF006` flags a `create_task` whose result is discarded.

Failure-mode check, for every task or thread started: **who awaits this, who cancels it on
shutdown, and where does its exception go?**

## Every text read and write names its encoding [R:open-names-its-encoding]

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
every call that relies on the default; turn it on in the test run. ruff's `PLW1514` flags
`open` without `encoding`. PEP 686 makes UTF-8 mode the default in a later version — which
will change the default, not the principle: an argument whose meaning changes with the
interpreter version is one to write down.

This is `[R:xplat-fixtures]` at the level of an API call: the bug lives exactly where the
platforms differ, and a suite that runs on one platform cannot see it.

Failure-mode check, for every text read or write: **what does this line do on a Windows
machine with a cp1252 locale, given a file containing one non-ASCII character?**

## A subprocess is run from an argument list, and its exit status is checked [R:subprocess-run-checks-its-exit]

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
* **Name the interpreter deliberately.** Run Python with `sys.executable`, never `"python"`,
  which is whichever interpreter `PATH` finds first; for any other tool, `shutil.which` makes
  the resolution explicit and testable.

ruff's `PLW1510` (`subprocess.run` without `check`) and `S602`/`S603` (a shell, and untrusted
input) hold the mechanical half.

Failure-mode check, for every external command: **if this exits non-zero, which line notices —
and what does a filename with a space do to it?**

## The GIL serialises bytecode, not your invariants: shared state still needs a lock [R:the-gil-is-not-a-lock]

The GIL guarantees that one thread executes Python bytecode at a time. It does not guarantee
that **your** operation runs without another thread's in the middle of it: the interpreter
may switch threads between any two bytecodes, and almost nothing worth protecting is one
bytecode.

```python
counter += 1                  # load, add, store: a switch can land between them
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

The free-threaded build (PEP 703, `python3.13t` onwards) has no GIL. Code that was correct
only because of it — the unlocked counter that never happened to lose an update — becomes
visibly wrong there. Write as if the GIL did not exist, and the question has one answer on
both builds.

Failure-mode check, for every piece of state two threads can reach: **which lock covers the
whole invariant, and what happens if the switch comes between these two lines?**

## Test for None with `is None`, never by truthiness, and use `is` for nothing but singletons [R:truthiness-is-not-presence]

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

`is` compares identity. Use it for singletons — `None`, `Ellipsis`, `NotImplemented` — and
for enum members, and for nothing else. `x is 256` is true on CPython and `x is 257` may not
be, because small integers are cached; string identity depends on interning. The answer
changes with the value and the implementation, which is the worst kind of correct in
testing — `[R:identity-is-not-equality-for-boxes]` is the same hazard in Java. ruff's
`F632` flags `is` against a literal, and the interpreter itself warns since 3.8.

This is `[R:no-sentinel-values]` at the level of the language: `None` is the one value whose
meaning is *absent*, and `is None` is the one test that means only that.

Failure-mode check, for every condition on a value that may be absent: **can this value be
0, empty or False legitimately — and if it is, which branch runs?**

<!-- relearn:generated v0.1.0 sha256=4e8d358d892db209adface787c64914c7c60b52f34b581b5a55d5091f4488493 rules=R:a-cancelled-await-leaves-shared-state-whole,R:a-closure-binds-the-name-not-the-value,R:a-copy-is-one-level-deep,R:a-coroutine-never-blocks-the-loop,R:a-datetime-carries-its-zone,R:a-default-argument-is-evaluated-once,R:a-match-ends-in-assert-never,R:a-type-hint-is-checked-or-it-is-a-comment,R:a-value-type-is-frozen-and-validated,R:a-with-block-owns-the-resource,R:an-iterator-is-consumed-once,R:catch-only-what-you-can-handle,R:every-task-has-an-owner,R:open-names-its-encoding,R:subprocess-run-checks-its-exit,R:the-gil-is-not-a-lock,R:truthiness-is-not-presence -- DO NOT EDIT; regenerate with `relearn build` -->
