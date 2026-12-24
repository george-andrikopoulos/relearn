"""What a tool runner in Python needs to hold the rules. Standard library only. Copy the functions you use, and ban the
raw call beside each one (python/ruff.toml, ast-grep/)."""
import contextlib, hashlib, json, os, re, signal, subprocess, sys, time
from pathlib import Path


# ---- R:a-stdio-server-owns-its-stdout ------------------------------------------------------------------------------

def own_stdout():
    """Call it first, before any other import. It returns the protocol's own stream, and points file descriptor 1 at
    standard error: a print here, in a library, in C code or in a child process can no longer reach the client."""
    protocol = os.fdopen(os.dup(1), "w", encoding="utf-8", newline="\n")
    os.dup2(2, 1)
    sys.stdout = sys.stderr
    return protocol


# ---- R:a-stopped-command-takes-its-children --------------------------------------------------------------------------

def _job(child):
    """Windows: a job object holds every descendant, also one whose own parent has ended. `taskkill /T` does not."""
    import ctypes
    from ctypes import wintypes
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.CreateJobObjectW.restype = wintypes.HANDLE
    k.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    k.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
    k.CloseHandle.argtypes = [wintypes.HANDLE]
    job, handle = k.CreateJobObjectW(None, None), wintypes.HANDLE(int(child._handle))
    if not job or not k.AssignProcessToJobObject(job, handle):
        child.kill()
        raise ctypes.WinError(ctypes.get_last_error())
    ctypes.WinDLL("ntdll").NtResumeProcess(handle)  # it was started suspended, so it had no child before this
    return k, job


@contextlib.contextmanager
def group(words, **more):
    """Starts a program without a shell in a group of its own. The whole group is gone when the block is left, whatever
    ended it: a return, a timeout, a cancel or an error."""
    if isinstance(words, str):
        raise TypeError("a list of words, not a line for a shell")
    suspended = 0x4
    own = {"creationflags": suspended} if os.name == "nt" else {"start_new_session": True}
    child = subprocess.Popen(words, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **own, **more)
    k, job = _job(child) if os.name == "nt" else (None, None)
    try:
        yield child
    finally:
        if job:
            k.TerminateJobObject(job, 1)
            k.CloseHandle(job)
        else:
            for sig, wait in ((signal.SIGTERM, 0.5), (signal.SIGKILL, 0)):
                with contextlib.suppress(ProcessLookupError, PermissionError):
                    os.killpg(child.pid, sig)
                    end = time.monotonic() + wait
                    while time.monotonic() < end and child.poll() is None:
                        time.sleep(0.01)
        child.stdout.close()  # a child that got away may hold the other end: do not read to its end
        child.wait()


# ---- R:a-file-tool-checks-the-path-after-its-links -------------------------------------------------------------------

class Outside(ValueError):
    pass


def inside(root, path):
    """The real path of `path`, which lies in `root` after every link was followed. A last part that is a link to
    nothing is refused. The tree can still change between this and the open: where the agent runs commands of its own,
    open through a folder handle instead."""
    root = Path(root).resolve(strict=True)
    asked = root / path
    real = asked.resolve()
    if not real.is_relative_to(root) or (asked.is_symlink() and not asked.exists()):
        raise Outside("this path is not in the workspace")
    return real


# ---- R:a-tool-call-with-broken-arguments-does-not-run ----------------------------------------------------------------

class Refused(ValueError):
    """Its text is the result of that call, marked as an error."""


def whole_arguments(text, schema, stop_reason):
    """The arguments of a call that arrived whole. No default, and no repair."""
    if stop_reason != "tool_use":
        raise Refused("Not run: your message ended before the arguments were complete.")
    try:
        got = json.loads(text if text.strip() else "{}", parse_constant=lambda c: (_ for _ in ()).throw(ValueError(c)))
    except ValueError as e:
        raise Refused(f"Not run: the arguments are not valid JSON: {e}") from e
    if not isinstance(got, dict):
        raise Refused("Not run: the arguments must be one JSON object.")
    if missing := [n for n in schema.get("required", []) if n not in got]:
        raise Refused(f"Not run: missing {', '.join(missing)}.")
    return got  # then check it against the whole schema, with the validator you use


# ---- R:a-tool-name-is-short-and-unique -------------------------------------------------------------------------------

def short(server, tool, limit=64):
    full = f"{server}__{tool}"
    safe = re.sub(r"[^A-Za-z0-9_-]", "_", full)
    if safe == full and len(full) <= limit and full.split("__") == [server, tool]:
        return full
    pair = json.dumps([server, tool])
    return f"{safe[:limit - 9]}_{hashlib.sha256(pair.encode()).hexdigest()[:8]}"


# ---- R:a-tool-answer-has-a-size-limit --------------------------------------------------------------------------------

def sent(text):
    return len(json.dumps(text, ensure_ascii=False).encode())


def clip(text, lines=2000, limit=50_000):
    """The whole text, or its start and its end with a line between them that says what is missing."""
    rows = text.split("\n")
    if len(rows) <= lines and sent(text) <= limit:
        return text
    head, tail = "\n".join(rows[: lines // 2]), "\n".join(rows[-(lines // 2):])
    half = (limit - 200) // 2
    while sent(head) > half:
        head = head[: len(head) * half // sent(head)]
    while sent(tail) > half:
        tail = tail[len(tail) - len(tail) * half // sent(tail):]
    return f"{head}\n[truncated: {len(text)} characters and {len(rows)} lines in all. Ask for a part of it.]\n{tail}"


# ---- R:a-tool-call-keeps-its-result ----------------------------------------------------------------------------------

def parts(message, kind):
    content = message.get("content")
    return [p for p in content if p.get("type") == kind] if isinstance(content, list) else []


def half_pairs(messages):
    """Every call without its result in the next message, and every result without its call in the one before, in the
    Messages API form. Raise on a list that is not empty in the one place that sends."""
    wrong = []
    for i, m in enumerate(messages):
        calls = [p["id"] for p in parts(m, "tool_use")]
        answers = [p["tool_use_id"] for p in parts(messages[i + 1], "tool_result")] if i + 1 < len(messages) else []
        wrong += [f"message {i}: call {c} has no result" for c in calls if answers.count(c) != 1]
        before = [p["id"] for p in parts(messages[i - 1], "tool_use")] if i else []
        wrong += [f"message {i}: a result for {p['tool_use_id']}, which nobody called"
                  for p in parts(m, "tool_result") if p["tool_use_id"] not in before]
    return wrong


def cut(messages, keep):
    start = max(len(messages) - keep, 0)
    while start and start < len(messages) and parts(messages[start], "tool_result"):
        start -= 1
    return messages[start:]


def finish_open_calls(messages, why="Stopped before it finished."):
    """A history that may end in the middle, made whole: a call without a result gets one that says so, and a result
    without its call goes."""
    out = []
    for m in [*messages, {"role": "user", "content": []}]:
        open_calls = [p["id"] for p in parts(out[-1], "tool_use")] if out else []
        results = {p["tool_use_id"]: p for p in parts(m, "tool_result")}
        made = {"type": "tool_result", "is_error": True, "content": why}
        if open_calls:
            out.append({"role": "user", "content": [results.get(c, {**made, "tool_use_id": c}) for c in open_calls]})
        rest = m["content"]
        if results:
            rest = [p for p in rest if p.get("type") != "tool_result"]
        if rest:
            out.append({**m, "content": rest})
    return out
