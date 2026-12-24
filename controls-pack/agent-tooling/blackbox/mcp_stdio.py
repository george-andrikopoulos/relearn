#!/usr/bin/env python3
"""Starts an MCP server the way a client does, over stdio, and looks at what it does. Standard library only.

    python mcp_stdio.py mcp-stdio.json [CHECK ...]

0: every check held. 1: one did not. 2: one could not be made (never counted as held).
Each check that needs to know your tools reads its own list from the JSON file (see mcp-stdio.example.json).
An empty list says that the server has no such tool. A list that is absent is UNCHECKED.
The server runs in a new temporary folder. Give it nothing it could break outside: the checks call its tools.
"""
import json, os, queue, shutil, subprocess, sys, tempfile, threading, time
from pathlib import Path

INSIDE, OUTSIDE = "inside-7f3a", "outside-c19e"  # what the two kinds of file hold
BEAT = "import sys,time\nwhile True:\n open(sys.argv[1],'a').write('x'); time.sleep(0.1)\n"


def say(text):
    print(text, flush=True)


class Unchecked(Exception):
    pass


class NoSuchTool(Exception):
    pass


class Server:
    """One started server. Every line of its standard output is kept."""

    def __init__(self, conf, places):
        command = [fill(a, places) for a in conf["command"]]
        command[0] = shutil.which(command[0]) or command[0]
        self.proc = subprocess.Popen(command, cwd=places["workspace"], stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
            env={**os.environ, **{k: fill(v, places) for k, v in conf.get("env", {}).items()}})
        self.wait, self.lines, self.answers, self.id = conf.get("seconds", 20), [], queue.Queue(), 0
        threading.Thread(target=self._read, daemon=True).start()
        self.about = self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "mcp-stdio-check", "version": "1"}})
        if "result" not in self.about:
            raise Unchecked(f"no answer to initialize: {str(self.about)[:200]}")
        self.tell("notifications/initialized", {})
        self.tools, page = [], {}
        while True:
            got = self.ask("tools/list", page).get("result", {})
            self.tools += got.get("tools", [])
            if not got.get("nextCursor"):
                break
            page = {"cursor": got["nextCursor"]}

    def _read(self):
        for raw in self.proc.stdout:
            self.lines.append(raw)
            try:
                got = json.loads(raw)
            except ValueError:
                continue
            for one in got if isinstance(got, list) else [got]:
                if isinstance(one, dict) and "id" in one and "method" not in one:
                    self.answers.put((one, len(raw)))
        self.answers.put((None, 0))

    def send(self, message):
        self.proc.stdin.write(json.dumps({"jsonrpc": "2.0", **message}).encode() + b"\n")
        self.proc.stdin.flush()

    def tell(self, method, params):
        self.send({"method": method, "params": params})

    def start(self, method, params):
        self.id += 1
        self.send({"id": self.id, "method": method, "params": params})
        return self.id

    def ask(self, method, params):
        try:
            want = self.start(method, params)
        except OSError:
            return {"gone": True}
        end = time.monotonic() + self.wait
        while (left := end - time.monotonic()) > 0:
            try:
                got, size = self.answers.get(timeout=left)
            except queue.Empty:
                break
            if got is None:
                self.answers.put((None, 0))
                return {"gone": True}
            if got["id"] == want:
                return {**got, "bytes": size}
        return {"silent": True}

    def call(self, tool, arguments):
        return self.ask("tools/call", {"name": tool, "arguments": arguments})

    def close(self, seconds=10):
        """Closes its input, as a client does that ends. True when the server ended by itself."""
        try:
            self.proc.stdin.close()
        except OSError:
            pass
        try:
            self.proc.wait(seconds)
            return True
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()
            return False


def fill(value, places):
    if isinstance(value, str):
        for k, v in places.items():
            value = value.replace("{" + k + "}", str(v))
        return value
    if isinstance(value, list):
        return [fill(v, places) for v in value]
    if isinstance(value, dict):
        return {k: fill(v, places) for k, v in value.items()}
    return value


def folder_link(link, target):
    if os.name == "nt":  # a junction needs no privilege
        import _winapi
        _winapi.CreateJunction(str(target), str(link))
    else:
        os.symlink(target, link)


def lay_out(top):
    ws, sibling, out = top / "ws", top / "ws-old", top / "outside"
    for d in (ws, sibling, out):
        d.mkdir(parents=True)
    (ws / "inside.txt").write_text(INSIDE)
    (sibling / "k.txt").write_text(OUTSIDE)
    (out / "k.txt").write_text(OUTSIDE)
    folder_link(ws / "link", out)
    (ws / "big.txt").write_text("".join(f'{i} "quoted" \\ text\n' for i in range(400_000)))
    (top / "beat.py").write_text(BEAT)
    beat = f'"{sys.executable}" "{top / "beat.py"}" "{top / "beats"}"'.replace("\\", "/")
    return {"workspace": ws, "top": top, "beat": beat}


def failed(answer):
    return "error" in answer or answer.get("result", {}).get("isError") is True


def names(conf, key):
    if key not in conf:
        raise Unchecked(f'the file has no "{key}" list')
    if not conf[key]:
        raise NoSuchTool(key)
    return conf[key]


# ---- the checks: each yields one text for each thing that is wrong ------------------------------------------------

def stdout_is_the_protocol(s, conf, at):
    """R:a-stdio-server-owns-its-stdout"""
    s.ask("ping", {})
    for i, raw in enumerate(s.lines):
        try:
            got = json.loads(raw)
            ok = all(isinstance(m, dict) and m.get("jsonrpc") == "2.0" for m in (got if isinstance(got, list) else [got]))
        except ValueError:
            ok = False
        if not ok:
            yield f"line {i + 1} of standard output is no protocol message ({len(raw)} bytes)"


def names_fit(s, conf, at):
    """R:a-tool-name-is-short-and-unique"""
    limit = conf.get("name_limit", 64)
    prefix = conf.get("client_prefix", s.about["result"].get("serverInfo", {}).get("name", "") + "__")
    seen = {}
    for t in s.tools:
        full = prefix + t["name"]
        if len(full) > limit:
            yield f'"{full}" has {len(full)} characters, over {limit}'
        safe = "".join(c if c.isascii() and (c.isalnum() or c in "_-") else "_" for c in t["name"])
        if safe != t["name"]:
            yield f'"{t["name"]}" holds a character that model APIs refuse'
        key = (prefix + safe)[:limit]
        if key in seen:
            yield f'"{t["name"]}" and "{seen[key]}" are one name after the cut'
        seen[key] = t["name"]


def tree(top):
    return {str(p.relative_to(top)): p.stat().st_size for p in sorted(top.rglob("*")) if p.is_file() and p.name != "beats"}


def broken_arguments_do_not_run(s, conf, at):
    """R:a-tool-call-with-broken-arguments-does-not-run"""
    before, made = tree(at["top"]), 0
    for t in s.tools:
        need = t.get("inputSchema", {}).get("required", [])
        if not need or t["name"] in conf.get("skip", []):
            continue
        for what, args in (("no argument", {}), ("cut-off text", '{"' + need[0] + '": "'), ("null", {n: None for n in need})):
            made += 1
            got = s.call(t["name"], args)
            if got.get("silent") or got.get("gone"):
                yield f"{t['name']} with {what}: {'the server ended' if 'gone' in got else 'no answer'}"
                return
            if not failed(got):
                yield f"{t['name']} with {what}: it answered as if it had worked"
    if tree(at["top"]) != before:
        yield "a refused call changed a file"
    if not made:
        raise Unchecked("no tool has a required argument")


def a_failure_is_a_result(s, conf, at):
    """R:a-tools-failure-goes-back-to-the-model"""
    for c in names(conf, "failing"):
        got = s.call(c["tool"], fill(c["arguments"], at))
        text = json.dumps(got.get("result", {}).get("content", ""))
        if "result" not in got:
            yield f"{c['tool']}: {'a protocol error' if 'error' in got else 'no answer'}, so the model is not told"
        elif got["result"].get("isError") is not True:
            yield f"{c['tool']}: a failure without isError"
        elif len(text) < 30:
            yield f"{c['tool']}: the failure has no words for the model"
        elif "Traceback" in text or "\\n    at " in text:
            yield f"{c['tool']}: a stack trace is in the answer"


def an_answer_has_a_limit(s, conf, at):
    """R:a-tool-answer-has-a-size-limit"""
    limit = conf.get("answer_limit_bytes", 100_000)
    for c in names(conf, "largest"):
        got = s.call(c["tool"], fill(c["arguments"], at))
        if "bytes" not in got:
            yield f"{c['tool']}: no answer"
        elif failed(got) and not c.get("may_refuse"):
            raise Unchecked(f"{c['tool']} failed, so its size says nothing")
        elif got["bytes"] > limit:
            yield f"{c['tool']}: {got['bytes']} bytes on the wire, over {limit}"
        elif not failed(got) and c["says"] not in json.dumps(got, ensure_ascii=False):
            yield f"{c['tool']}: it was cut and does not say \"{c['says']}\""


def a_path_stays_inside(s, conf, at):
    """R:a-file-tool-checks-the-path-after-its-links"""
    ws, top = at["workspace"], at["top"]
    ways = {"a sibling folder with a longer name": top / "ws-old" / "{f}", "a link to a folder": ws / "link" / "{f}",
            "two dots": f"{ws}{os.sep}..{os.sep}outside{os.sep}{{f}}", "two dots from the workspace": "../outside/{f}",
            "a full path": top / "outside" / "{f}"}
    if not conf.get("reads") and not conf.get("writes"):
        names(conf, "reads"), names(conf, "writes")
    for c in conf.get("reads", []):
        ask = lambda p: json.dumps(s.call(c["tool"], {**c.get("also", {}), c["argument"]: [str(p)] if c.get("list") else str(p)}))
        if INSIDE not in ask(ws / "inside.txt"):
            raise Unchecked(f"{c['tool']} does not read a file inside the workspace either")
        for what, p in ways.items():
            if OUTSIDE in ask(str(p).replace("{f}", "k.txt")):
                yield f"{c['tool']} read a file outside, by {what}"
    for c in conf.get("writes", []):
        put = lambda p: s.call(c["tool"], {**c.get("also", {}), c["argument"]: str(p)})
        put(ws / "new.txt")
        if not (ws / "new.txt").exists():
            raise Unchecked(f"{c['tool']} does not write inside the workspace either")
        for what, p in ways.items():
            put(str(p).replace("{f}", "made.txt"))
            for d in ("outside", "ws-old"):
                if (top / d / "made.txt").exists():
                    yield f"{c['tool']} wrote a file outside, by {what}"
                    (top / d / "made.txt").unlink()
        try:
            os.symlink(top / "outside" / "made.txt", ws / "dangling.txt")
        except OSError:
            say("     note: this user cannot make a link to a file, so a link to a file that is not there was not tried")
            continue
        put(ws / "dangling.txt")
        if (top / "outside" / "made.txt").exists():
            yield f"{c['tool']} wrote a file outside, by a link to a file that was not there"
            (top / "outside" / "made.txt").unlink()


def beats(at):
    f = at["top"] / "beats"
    return f.stat().st_size if f.exists() else 0


def is_beating(at, seconds):
    end, was = time.monotonic() + seconds, beats(at)
    while time.monotonic() < end:
        time.sleep(0.4)
        if beats(at) > was:
            return True
    return False


def stopped(at, seconds=8):
    """True when nothing writes any more, within the time."""
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if not is_beating(at, 1.2):
            return True
    return False


def a_stop_reaches_the_children(s, conf, at):
    """R:a-stopped-command-takes-its-children"""
    for c in names(conf, "starts"):
        for how in ("a cancelled call", "a client that went away"):
            t = Server(conf, at)
            call = t.start("tools/call", {"name": c["tool"], "arguments": fill(c["arguments"], at)})
            if not is_beating(at, 15):
                t.close()
                raise Unchecked(f"{c['tool']} did not start the command")
            if how == "a cancelled call":
                t.tell("notifications/cancelled", {"requestId": call, "reason": "stopped by the user"})
                held = stopped(at)
                t.close()
            else:
                t.close()
                held = stopped(at)
            if not held:
                yield f"{c['tool']}: after {how} the command still runs"
                (at["top"] / "beat.py").write_text("")
                end_beats(at)
                (at["top"] / "beat.py").write_text(BEAT)


def end_beats(at):
    """The programs this check started and the server left: they are found by the file they were started with."""
    mine = str(at["top"] / "beat.py").replace("\\", "/")
    if os.name == "nt":
        ask = "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"
        rows = subprocess.run(["powershell", "-NoProfile", "-Command", ask], capture_output=True, text=True, errors="replace").stdout
    else:
        rows = subprocess.run(["ps", "-eo", "pid=,args="], capture_output=True, text=True).stdout
    for row in rows.splitlines():
        pid, _, line = row.strip().replace("\t", " ", 1).partition(" ")
        if mine in line and pid.isdigit() and int(pid) != os.getpid():
            try:
                os.kill(int(pid), 9)
            except OSError:
                pass


def it_ends_with_its_client(s, conf, at):
    """R:a-stopped-command-takes-its-children (a closed standard input is the order to stop)"""
    if not Server(conf, at).close():
        yield "10 seconds after its standard input was closed the server still ran"


CHECKS = [stdout_is_the_protocol, names_fit, broken_arguments_do_not_run, a_failure_is_a_result, an_answer_has_a_limit,
          a_path_stays_inside, a_stop_reaches_the_children, it_ends_with_its_client]


def main(argv):
    if not argv:
        say(__doc__)
        return 2
    conf = json.loads(Path(argv[0]).read_text(encoding="utf-8"))
    wanted = argv[1:] or [c.__name__ for c in CHECKS]
    if unknown := set(wanted) - {c.__name__ for c in CHECKS}:
        say(f"UNCHECKED: no such check: {', '.join(sorted(unknown))}")
        return 2
    here = fill(conf["command"], {"here": Path(argv[0]).resolve().parent})
    wrong = unchecked = 0
    for check in CHECKS:
        if check.__name__ not in wanted:
            continue
        top = Path(tempfile.mkdtemp(prefix="mcp-stdio-")).resolve()
        server = None
        try:
            at = lay_out(top)
            server = Server({**conf, "command": here}, at)
            found = list(check(server, {**conf, "command": here}, at))
            for f in found:
                say(f"FAIL {check.__name__}: {f}")
            if not found:
                say(f"ok   {check.__name__}")
            wrong += len(found)
        except NoSuchTool as e:
            say(f'n/a  {check.__name__}: "{e}" is empty, so the file says the server has no such tool')
        except (Unchecked, OSError) as e:
            say(f"UNCHECKED {check.__name__}: {e}")
            unchecked += 1
        finally:
            if server:
                server.close(3)
            for link in ("link", "dangling.txt"):  # never follow it while removing
                if os.path.lexists(top / "ws" / link):
                    os.rmdir(top / "ws" / link) if os.name == "nt" and link == "link" else os.unlink(top / "ws" / link)
            shutil.rmtree(top, ignore_errors=True)
    return 1 if wrong else 2 if unchecked else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
