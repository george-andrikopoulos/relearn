"""Checks on what runs and who owns it: tasks, blocking calls, resources, errors, time, processes, locks."""

from __future__ import annotations

import ast
import re
from collections.abc import Iterator

from mypy.types import CallableType, Overloaded, ProperType, get_proper_type

from .model import FUNCTIONS, File, argument, defines, exactly, info, is_a, members, splats, unknown
from .values import MUTATORS

DEFS = (ast.FunctionDef, ast.AsyncFunctionDef)
# A name that ends in "." stands for everything below it.
BLOCKING = tuple(
    """time.sleep builtins.input os.system os.popen os.wait os.waitpid
    subprocess.run subprocess.call subprocess.check_call subprocess.check_output subprocess.getoutput
    subprocess.Popen.wait subprocess.Popen.communicate
    urllib.request.urlopen socket.create_connection _socket.getaddrinfo socket.getaddrinfo _socket.gethostbyname
    _socket.socket.connect _socket.socket.recv _socket.socket.sendall socket.socket.accept
    requests.api. requests.sessions.Session. httpx._api. httpx._client.Client. http.client.HTTPConnection.
    sqlite3. psycopg.connection.Connection. psycopg.cursor.Cursor. psycopg2. pymysql. MySQLdb.
    redis.client.Redis.execute_command redis.commands.core. smtplib. ftplib. paramiko.client.SSHClient. boto3.
    _thread.lock.acquire threading.Event.wait threading.Condition.wait threading.Thread.join threading.Barrier.wait
    queue.Queue.get queue.Queue.join concurrent.futures._base.Future.result concurrent.futures._base.wait
    multiprocessing.process.BaseProcess.join
    pathlib.Path.read_text pathlib.Path.write_text pathlib.Path.read_bytes pathlib.Path.write_bytes
    builtins.open pathlib.Path.open shutil.""".split()
)
NOT_BLOCKING = ("sqlite3.Row", "shutil.which", "shutil.get_terminal_size")


def matches(name: str, table: tuple[str, ...]) -> bool:
    return any(name == t or (t.endswith(".") and name.startswith(t)) for t in table)


def calls_in(file: File, function: ast.AST) -> Iterator[ast.Call]:
    """Calls that run when `function` runs, so not those inside a function it only defines."""
    for n in ast.walk(function):
        if isinstance(n, ast.Call) and file.function_of(n) is function:
            yield n


def methods_of(k: ast.ClassDef | None) -> set[str]:
    return {m.name for m in k.body if isinstance(m, DEFS)} if k else set()


# --- R:a-coroutine-never-blocks-the-loop
def blocking(files: list[File]) -> None:
    functions = dict[str, tuple[File, ast.AST]]()
    for file in files:
        for f in file.walk(ast.FunctionDef):
            assert isinstance(f, ast.FunctionDef)
            owner = file.class_of(f)
            yields = any(isinstance(n, (ast.Yield, ast.YieldFrom)) for n in ast.walk(f))
            if file.function_of(f) is None and not yields:
                functions[".".join([file.module, *([owner.name] if owner else []), f.name])] = (file, f)
    memo = dict[str, str | None]()

    def blocks(file: File, target: str) -> bool:
        return matches(target, (*BLOCKING, *file.config.blocking)) and not matches(target, NOT_BLOCKING)

    def why(name: str) -> str | None:
        """The chain from `name` to a call that blocks, or None."""
        if name in memo:
            return memo[name]
        memo[name] = None
        file, f = functions[name]
        for c in calls_in(file, f):
            for target in file.callees(c):
                if blocks(file, target):
                    memo[name] = f"{name} -> {target}"
                elif target in functions and (deeper := why(target)):
                    memo[name] = f"{name} -> {deeper}"
        return memo[name]

    for file in files:
        for f in file.walk(ast.AsyncFunctionDef):
            for c in calls_in(file, f):
                if isinstance(file.parents[c], ast.Await):
                    continue
                for target in file.callees(c):
                    if blocks(file, target):
                        file.report(c, "blocks-the-loop", f"{target} stops every task: the async form, or to_thread")
                    elif target in functions and (chain := why(target)):
                        file.report(c, "blocks-the-loop", f"{chain} stops every task")


# --- R:every-task-has-an-owner
STARTERS = {
    "asyncio.tasks.create_task", "asyncio.tasks.ensure_future", "asyncio.create_task", "asyncio.ensure_future",
    "asyncio.events.AbstractEventLoop.create_task", "asyncio.base_events.BaseEventLoop.create_task",
    "asyncio.tasks.gather", "asyncio.gather", "threading.Thread", "threading.Timer",
    "_thread.start_new_thread", "asyncio.Task", "_asyncio.Task", "?.create_task", "?.ensure_future", "?.create_background_task",
}  # fmt: skip
SUBMITS = ("submit", "map", "run_in_executor", "run_coroutine_threadsafe")


def tasks(file: File) -> None:
    for c in file.walk(ast.Call):
        assert isinstance(c, ast.Call)
        for target in file.callees(c):
            if target.rpartition(".")[2] in ("subprocess_exec", "subprocess_shell"):
                file.report(c, "raw-child", f"{target}: asyncio.to_thread(lib.child.run, ...)")
            if target in STARTERS:
                file.report(c, "task-without-owner", f"{target}: a TaskGroup, or TaskOwner.start for a long life")
            elif target.rpartition(".")[2] in SUBMITS and target.startswith(("concurrent.futures.", "asyncio.")):
                file.report(c, "result-may-be-unread", f"{target}: owned.run_all or asyncio.to_thread raises the failure")


# --- R:a-cancelled-await-leaves-shared-state-whole
def shared_futures(file: File) -> None:
    for a in file.walk(ast.Await):
        assert isinstance(a, ast.Await)
        t = file.type_of(a.value)
        if isinstance(a.value, (ast.Attribute, ast.Subscript)) and is_a(t, "_asyncio.Future", "asyncio.futures.Future"):
            message = f"cancelling this task cancels `{ast.unparse(a.value)}` for all who wait: asyncio.shield"
            file.report(a, "cancel-reaches-shared-future", message)


def half_cleanups(file: File) -> None:
    """`except Exception: <undo>; raise` around an await: a cancel is a BaseException and passes the undo by."""
    for t in file.walk(ast.Try):
        assert isinstance(t, ast.Try)
        if t.finalbody or not isinstance(file.function_of(t), ast.AsyncFunctionDef):
            continue
        inner = [n for s in t.body for n in ast.walk(s) if isinstance(n, (ast.Await, ast.AsyncFor, ast.AsyncWith))]
        caught = [ast.unparse(h.type) if h.type else "BaseException" for h in t.handlers]
        if not inner or any("BaseException" in c or "Cancelled" in c or "cancelled" in c for c in caught):
            continue
        for h, name in zip(t.handlers, caught, strict=True):
            undo = [s for s in h.body[:-1] if not is_log(s)]
            last = h.body[-1]
            if re.search(r"\bException\b", name) and undo and isinstance(last, ast.Raise) and last.exc is None:
                message = f"`{ast.unparse(undo[0]).splitlines()[0]}` does not run when the await is cancelled: except BaseException, or finally"
                file.report(h, "cancel-skips-the-undo", message)


def is_log(s: ast.stmt) -> bool:
    call = s.value if isinstance(s, ast.Expr) else None
    return isinstance(call, ast.Call) and bool(re.search(r"(?i)\blog|print|warn|capture_exception", ast.unparse(call.func)))


# --- R:close-an-async-generator-with-aclosing
def managed(f: ast.FunctionDef | ast.AsyncFunctionDef) -> bool:
    return any("contextmanager" in ast.unparse(d) or "fixture" in ast.unparse(d) for d in f.decorator_list)


def held_by_with(file: File, e: ast.expr) -> bool:
    """`e` is the `as` name of an `async with` around it."""
    return isinstance(e, ast.Name) and any(
        isinstance(i.optional_vars, ast.Name) and i.optional_vars.id == e.id
        for w in file.ancestors(e)
        if isinstance(w, ast.AsyncWith)
        for i in w.items
    )


def makes_generator(t: ProperType | None) -> bool:
    """Its class writes `__aiter__` as an async generator, so each loop over it starts a new one."""
    cls = info(t)
    symbol = cls.get("__aiter__") if cls and not defines(t, "asend") else None
    made = get_proper_type(symbol.type) if symbol else None
    return isinstance(made, CallableType) and defines(get_proper_type(made.ret_type), "asend")


def async_generators(file: File) -> None:
    for n in file.walk(ast.AsyncFor, ast.comprehension):
        if not isinstance(n, ast.AsyncFor) and not (isinstance(n, ast.comprehension) and n.is_async):
            continue
        t = file.type_of(n.iter)
        if held_by_with(file, n.iter):
            continue
        if makes_generator(t):
            file.report(n.iter, "async-generator-left-open", f"`{ast.unparse(n.iter)}.__aiter__()` starts one: hold that in aclosing")
        abstract = exactly(t, "typing.AsyncIterator", "typing.AsyncIterable")
        if (defines(t, "aclose") and defines(t, "asend")) or abstract or unknown(t):
            file.report(n.iter, "async-generator-left-open", f"`{ast.unparse(n.iter)}`: hold it in contextlib.aclosing")
    for c in file.walk(ast.Call):
        assert isinstance(c, ast.Call)
        if "builtins.anext" in file.callees(c) and c.args and not held_by_with(file, c.args[0]):
            if defines(file.type_of(c.args[0]), "aclose"):
                file.report(c, "async-generator-left-open", f"`{ast.unparse(c)}`: hold it in contextlib.aclosing")
    for f in file.walk(ast.AsyncFunctionDef):
        assert isinstance(f, ast.AsyncFunctionDef)
        yields = any(isinstance(n, ast.Yield) and file.function_of(n) is f for n in ast.walk(f))
        if yields and not managed(f) and f.returns is not None and "AsyncGenerator" not in ast.unparse(f.returns):
            file.report(f, "async-generator-hidden", f"`{f.name}` has aclose(), and its return type does not say so")


# --- R:a-with-block-owns-the-resource
CLOSERS = ("close", "aclose", "cleanup", "shutdown", "terminate")
KEEPS = ("enter_context", "enter_async_context", "push", "closing", "aclosing", "enterContext", "callback")
CHAINED = ("__enter__", "__aenter__", "detach", "enter_context", "enter_async_context", "enterContext")
NO_CLOSE_ON_EXIT = ("sqlite3.Connection",)
HARMLESS = ("io.StringIO", "io.BytesIO", "_io.StringIO", "_io.BytesIO", "tarfile.ExFileObject")
LOCKS = ("_thread.lock", "_thread.RLock", "threading.Lock", "threading.RLock", "threading.Condition")


def is_resource(t: ProperType | None) -> bool:
    if info(t) is None or exactly(t, *HARMLESS):
        return False
    return (defines(t, "__exit__") or defines(t, "__aexit__")) and any(defines(t, c) for c in CLOSERS)


def makers(files: list[File]) -> set[str]:
    """The project's own functions that return a resource they opened, so their caller has to close it."""
    known = set[str]()
    while True:
        before = len(known)
        for file in files:
            for c in file.walk(ast.Call):
                assert isinstance(c, ast.Call)
                f = file.function_of(c)
                if isinstance(f, DEFS) and opens(file, c, files, known) and owner_of(file, c) == "caller":
                    k = file.class_of(f)
                    known.add(".".join([file.module, *([k.name] if k else []), f.name]))
        if len(known) == before:
            return known


def opens(file: File, c: ast.Call, files: list[File], makers: set[str]) -> bool:
    """A constructor, a library's function, or a maker. Another function may only hand out what somebody owns."""
    if not is_resource(file.type_of(c)) or (isinstance(c.func, ast.Attribute) and c.func.attr in CHAINED):
        return False
    of = file.type_of(c.func)
    constructor = isinstance(of, (CallableType, Overloaded)) and of.is_type_obj()
    packages = {f.module.split(".")[0] for f in files}
    names = file.callees(c)
    return constructor or bool(names & makers) or not any(n.split(".")[0] in {*packages, "?"} for n in names)


def resources(file: File, files: list[File], makers: set[str]) -> None:
    for c in file.walk(ast.Call):
        assert isinstance(c, ast.Call)
        own = isinstance(c.func, ast.Attribute) and ast.unparse(c.func.value) == "self"
        if not own and any(n.endswith((".lock.acquire", ".Lock.acquire", ".RLock.acquire")) for n in file.callees(c)):
            file.report(c, "acquired-outside-with", f"`{ast.unparse(c)}`: hold the lock in a with block")
        if not opens(file, c, files, makers):
            continue
        t = file.type_of(c)
        where = owner_of(file, c)
        if where == "with" and exactly(t, *NO_CLOSE_ON_EXIT):
            file.report(c, "with-does-not-close", f"`with` on {t} ends a transaction, not the connection: closing()")
        elif where == "nobody":
            file.report(c, "resource-without-with", f"`{ast.unparse(c)[:60]}` is a {t} that no with block closes")
    for y in file.walk(ast.Yield):
        f = file.function_of(y)
        if not isinstance(f, DEFS) or managed(f):
            continue
        for w in file.ancestors(y):
            if w is f:
                break
            if isinstance(w, (ast.With, ast.AsyncWith)) and any(is_resource(file.type_of(i.context_expr)) for i in w.items):
                file.report(y, "resource-across-yield", "stays open while the reader pauses: move the with block out")


def owner_of(file: File, c: ast.expr) -> str:
    p = file.parents[c]
    match p:
        case ast.Await() | ast.IfExp() | ast.NamedExpr() | ast.BoolOp():
            return owner_of(file, p)
        case ast.withitem():
            return "with"
        case ast.Return() | ast.Yield() | ast.Lambda():
            return "caller"
        case ast.Call() if ast.unparse(p.func).rpartition(".")[2] in KEEPS:
            return "closed"
        case (
            ast.Assign(targets=[ast.Attribute(value=ast.Name(id="self"))])
            | ast.AnnAssign(target=ast.Attribute(value=ast.Name(id="self")))
        ):
            k = file.class_of(c)
            return "object" if methods_of(k) & {"__exit__", "__aexit__"} or (k and k.bases) else "nobody"
        case ast.Assign(targets=[ast.Name(id=name)]) | ast.AnnAssign(target=ast.Name(id=name)):
            for n in ast.walk(file.function_of(c) or file.tree):
                if isinstance(n, ast.withitem):
                    if name in {x.id for x in ast.walk(n.context_expr) if isinstance(x, ast.Name)}:
                        return "with"
                if isinstance(n, ast.Return) and isinstance(n.value, ast.Name) and n.value.id == name:
                    return "caller"
                if isinstance(n, ast.Try) and any(closes(x, name) for s in n.finalbody for x in ast.walk(s)):
                    return "finally"
            return "nobody"
        case _:
            return "nobody"


def closes(n: ast.AST, name: str) -> bool:
    match n:
        case ast.Call(func=ast.Attribute(value=ast.Name(id=x), attr=verb)):
            return x == name and verb in CLOSERS
        case _:
            return False


# --- R:catch-only-what-you-can-handle
BUGS = {"AttributeError", "TypeError", "NameError", "AssertionError", "UnboundLocalError"}


def handlers(file: File) -> None:
    package = file.module.split(".")[0] + "."
    for t in file.walk(ast.Try):
        assert isinstance(t, ast.Try)
        for h in t.handlers:
            caught = {n.id for n in ast.walk(h.type) if isinstance(n, ast.Name)} if h.type else set[str]()
            if not caught & BUGS or isinstance(h.body[-1], ast.Raise):
                continue
            calls = [
                c for s in t.body for c in ast.walk(s)
                if isinstance(c, ast.Call) and not is_a(file.type_of(c), "builtins.BaseException")
            ]
            own = [c for c in calls if any(n.startswith(package) for n in file.callees(c))]
            if own:
                message = f"{', '.join(sorted(caught & BUGS))} from inside `{ast.unparse(own[0].func)}` is caught too"
                file.report(h, "own-bug-caught", message)


# --- R:a-kept-exception-keeps-its-frames
def kept_exceptions(file: File) -> None:
    shared = set[str]()
    for s in file.tree.body:
        if isinstance(s, ast.Assign) and is_a(file.type_of(s.value), "builtins.BaseException"):
            shared |= {t.id for t in s.targets if isinstance(t, ast.Name)}
    for r in file.walk(ast.Raise):
        assert isinstance(r, ast.Raise)
        if isinstance(r.exc, ast.Name) and r.exc.id in shared:
            file.report(r, "shared-exception-raised", f"`{r.exc.id}` gets one traceback longer with each raise")
    for h in file.walk(ast.ExceptHandler):
        assert isinstance(h, ast.ExceptHandler)
        for n in ast.walk(h) if h.name else ():
            match n:
                case ast.Assign(targets=[ast.Attribute(attr="__cause__" | "__context__")]):
                    continue
                case ast.Assign(value=v) | ast.AnnAssign(value=ast.expr() as v):
                    kept = holds(v, h.name)
                case ast.Call(func=ast.Attribute(attr=verb)) if verb in (*MUTATORS, "put", "put_nowait"):
                    kept = any(holds(a, h.name) for a in n.args)
                case _:
                    continue
            if kept and not dropped(file, n):
                file.report(n, "exception-kept", f"`{ast.unparse(n)}` keeps every frame: keep format_exception(...)")


def raised_locals(file: File) -> None:
    """`raise exc` from a local name: the exception holds its traceback, that holds this frame, and that holds `exc`."""
    for r in file.walk(ast.Raise):
        assert isinstance(r, ast.Raise)
        f = file.function_of(r)
        if not isinstance(r.exc, ast.Name) or not isinstance(f, (ast.FunctionDef, ast.AsyncFunctionDef)):
            continue
        name, around = r.exc.id, list(file.ancestors(r))
        if any(isinstance(a, ast.ExceptHandler) and a.name == name for a in around):
            continue
        ends = [s for a in around if isinstance(a, ast.Try) for s in a.finalbody]
        if any(clears(s, name) for s in ends):
            continue
        came = [n.value for n in ast.walk(f) if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == name for t in n.targets)]
        given = name in [x.arg for x in (*f.args.posonlyargs, *f.args.args, *f.args.kwonlyargs)]
        if given or any(not isinstance(v, ast.Call) or not made_here(file, v) for v in came if not is_none(v)):
            file.report(r, "raised-from-a-local", f"`{name}` and this frame now hold each other: finally: del {name}")


def made_here(file: File, v: ast.Call) -> bool:
    return ast.unparse(v.func).rpartition(".")[2][:1].isupper()


def is_none(v: ast.expr) -> bool:
    return isinstance(v, ast.Constant) and v.value is None


def clears(s: ast.stmt, name: str) -> bool:
    for n in ast.walk(s):
        match n:
            case ast.Delete(targets=targets) if any(isinstance(t, ast.Name) and t.id == name for t in targets):
                return True
            case ast.Assign(targets=[ast.Name(id=x)], value=ast.Constant(value=None)) if x == name:
                return True
            case _:
                pass
    return False


def holds(value: ast.expr, name: str | None) -> bool:
    match value:
        case ast.Name():
            return value.id == name
        case ast.Tuple(elts=items) | ast.List(elts=items):
            return any(holds(i, name) for i in items)
        case _:
            return False


def dropped(file: File, n: ast.AST) -> bool:
    """The name is deleted or set to None in a `finally` of the same function."""
    if not (isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name)):
        return False
    target = n.targets[0].id
    for t in ast.walk(file.function_of(n) or file.tree):
        for s in t.finalbody if isinstance(t, ast.Try) else ():
            match s:
                case ast.Delete(targets=[ast.Name(id=x)]) if x == target:
                    return True
                case ast.Assign(targets=[ast.Name(id=x)], value=ast.Constant(value=None)) if x == target:
                    return True
                case _:
                    pass
    return False


# --- R:a-datetime-carries-its-zone
def datetimes(file: File) -> None:
    if file.path.rpartition("/")[2] == file.config.clock:
        return
    for n in file.walk(ast.Call, ast.Attribute, ast.Name):
        if isinstance(n, ast.Attribute) and isinstance(file.parents[n], ast.Attribute):
            continue
        if isinstance(n, ast.Name) and not isinstance(n.ctx, ast.Load):
            continue
        if any(is_a(m, "datetime.datetime") for m in members(file.type_of(n))):
            file.report(n, "raw-datetime", f"`{ast.unparse(n)[:60]}` may be naive: parse it into Instant")


# --- R:open-names-its-encoding. The number is the position of `encoding`; None means keyword only.
TEXT: dict[str, int | None] = {
    "builtins.open": 3, "pathlib.Path.open": 2, "pathlib.Path.read_text": 0, "pathlib.Path.write_text": 1,
    "io.TextIOWrapper": 1, "_io.TextIOWrapper": 1, "io.open": 3, "_io.open": 3, "os.fdopen": 3,
    "tempfile.NamedTemporaryFile": 2, "tempfile.TemporaryFile": 2, "tempfile.SpooledTemporaryFile": 3,
    "gzip.open": 3, "bz2.open": 3, "lzma.open": None, "fileinput.input": None, "logging.FileHandler": 2,
    "logging.handlers.RotatingFileHandler": 4, "logging.handlers.TimedRotatingFileHandler": 4,
    "?.read_text": 0, "?.write_text": 1, "configparser.RawConfigParser.read": 1, "zipfile._path.Path.read_text": 0, "zipfile._path.Path.open": None,
}  # fmt: skip
CHILDREN = ("run", "Popen", "call", "check_call", "check_output", "getoutput", "getstatusoutput")
MODE_FIRST = ("pathlib.Path.open", "zipfile._path.Path.open", "tempfile.NamedTemporaryFile", "tempfile.TemporaryFile")
NO_MODE = ("read_text", "write_text", "TextIOWrapper", "FileHandler", "read", "input")
BINARY_BY_DEFAULT = ("tempfile.", "gzip.", "bz2.", "lzma.")


def encodings(file: File) -> None:
    for n in file.walk(ast.Name, ast.Attribute):
        p = file.parents[n]
        called = isinstance(p, ast.Call) and p.func is n
        if isinstance(n, (ast.Name, ast.Attribute)) and isinstance(n.ctx, ast.Load) and not called and not isinstance(p, ast.Attribute):
            if file.targets(n) & {"builtins.open", "pathlib.Path.open", "pathlib.Path.read_text", "pathlib.Path.write_text"}:
                file.report(n, "text-without-encoding", f"`{ast.unparse(n)}` is handed on, so no encoding can be named")
    for c in file.walk(ast.Call):
        assert isinstance(c, ast.Call)
        for target in file.callees(c):
            if target.startswith("subprocess.") and target.rpartition(".")[2] in CHILDREN:
                text = argument(c, "errors") or any(is_true(argument(c, k)) for k in ("text", "universal_newlines"))
                if (text or target.startswith("subprocess.get")) and not argument(c, "encoding"):
                    file.report(c, "text-without-encoding", f"{target} decodes with the encoding of the machine")
            elif target in TEXT and is_absent(argument(c, "encoding", TEXT[target])):
                if target.endswith(NO_MODE) or opens_text(c, target):
                    file.report(c, "text-without-encoding", f"{target} uses the encoding of the machine: name one")


def is_absent(e: ast.expr | None) -> bool:
    return e is None or (isinstance(e, ast.Constant) and e.value is None)


def opens_text(c: ast.Call, target: str) -> bool:
    mode = argument(c, "mode", 0 if target in MODE_FIRST else 1)
    if mode is None:
        return not target.startswith(BINARY_BY_DEFAULT)
    if not isinstance(mode, ast.Constant):
        return True
    text = str(mode.value)
    return "t" in text if target.startswith(BINARY_BY_DEFAULT[1:]) else "b" not in text


def is_true(e: ast.expr | None) -> bool:
    return isinstance(e, ast.Constant) and e.value is True


# --- R:a-forked-child-has-locks-and-no-threads
def forks(file: File) -> None:
    for c in file.walk(ast.Call):
        assert isinstance(c, ast.Call)
        for target in file.callees(c):
            last = target.rpartition(".")[2]
            if target in ("os.fork", "os.forkpty", "posix.fork", "pty.fork"):
                file.report(c, "forks", f"{target} copies locks and no threads: use spawn")
            elif last == "ProcessPoolExecutor" and argument(c, "mp_context", 1) is None and not splats(c):
                file.report(c, "start-method-not-named", "forks on Linux before 3.14: mp_context=get_context('spawn')")
            elif last in ("get_context", "set_start_method") and target.startswith("multiprocessing"):
                method = argument(c, "method", 0)
                if not (isinstance(method, ast.Constant) and method.value in ("spawn", "forkserver")):
                    file.report(c, "start-method-not-named", f"`{ast.unparse(c)}`: name 'spawn' or 'forkserver'")
            elif last in ("Process", "Pool", "Manager") and target.startswith("multiprocessing"):
                named = file.type_of(c.func.value) if isinstance(c.func, ast.Attribute) else None
                if not any(is_a(m, "multiprocessing.context.BaseContext") for m in members(named)):
                    file.report(c, "start-method-not-named", f"`{ast.unparse(c.func)}` uses the platform's default")


# --- R:the-gil-is-not-a-lock
def under_lock(file: File, n: ast.AST) -> bool:
    around = [i.context_expr for w in file.ancestors(n) if isinstance(w, ast.With) for i in w.items]
    return any(exactly(m, *LOCKS) for e in around for m in members(file.type_of(e)))


def called_locked(file: File, k: ast.ClassDef) -> set[str]:
    """Private methods that this class calls, and only calls while it holds a lock."""
    calls = dict[str, list[ast.Call]]()
    for c in ast.walk(k):
        match c:
            case ast.Call(func=ast.Attribute(value=ast.Name(id="self"), attr=name)) if name.startswith("_"):
                calls.setdefault(name, []).append(c)
            case _:
                pass
    safe = set[str]()
    while True:
        more = {
            name
            for name, sites in calls.items()
            if all(under_lock(file, c) or getattr(file.function_of(c), "name", "") in safe for c in sites)
        }
        if more <= safe:
            return safe
        safe |= more


def locks(file: File) -> None:
    """In a class that owns a lock, a field written under it in one method and without it in another."""
    for k in file.walk(ast.ClassDef):
        assert isinstance(k, ast.ClassDef)
        guarded, bare = set[str](), dict[str, ast.AST]()
        safe = {"__init__", "__new__", "__setstate__", *called_locked(file, k)}
        for f in k.body:
            if not isinstance(f, DEFS) or f.name in safe or f.name.endswith("_locked"):
                continue
            for n in ast.walk(f):
                if (name := written_field(n)) is None:
                    continue
                if under_lock(file, n):
                    guarded.add(name)
                else:
                    bare.setdefault(name, n)
        for name in sorted(guarded & bare.keys()):
            message = f"`self.{name}` is written under a lock elsewhere in {k.name}"
            file.report(bare[name], "written-without-its-lock", message)


def written_field(n: ast.AST) -> str | None:
    match n:
        case ast.Attribute(value=ast.Name(id="self"), attr=name, ctx=(ast.Store() | ast.Del())):
            return name
        case ast.Subscript(value=ast.Attribute(value=ast.Name(id="self"), attr=name), ctx=(ast.Store() | ast.Del())):
            return name
        case ast.Call(
            func=ast.Attribute(value=ast.Attribute(value=ast.Name(id="self"), attr=name), attr=verb)
        ) if verb in MUTATORS:
            return name
        case _:
            return None


# --- R:a-boundary-crossing-is-not-free
def crossings(file: File) -> None:
    for c in file.walk(ast.Call):
        assert isinstance(c, ast.Call)
        target = next((t for t in sorted(file.callees(c)) if t.split(".")[0] in file.config.native), None)
        if target is None:
            continue
        given = {n.id for x in c.args for n in ast.walk(x) if isinstance(n, ast.Name)}
        for a in file.ancestors(c):
            match a:
                case ast.ListComp() | ast.SetComp() | ast.GeneratorExp() | ast.DictComp():
                    targets: list[ast.expr] = [g.target for g in a.generators]
                case ast.For():
                    targets = [a.target]
                case _ if isinstance(a, FUNCTIONS):
                    break
                case _:
                    continue
            if given & {n.id for t in targets for n in ast.walk(t) if isinstance(n, ast.Name)}:
                file.report(c, "native-call-per-element", f"{target} crosses once per element: pass the collection")
                break


CHECKS = (
    tasks, shared_futures, half_cleanups, async_generators, handlers, kept_exceptions, raised_locals,
    datetimes, encodings, forks, locks, crossings,
)  # fmt: skip


def across_files(files: list[File]) -> None:
    """The checks that follow a call from one file into another."""
    blocking(files)
    known = makers(files)
    for file in files:
        resources(file, files, known)
