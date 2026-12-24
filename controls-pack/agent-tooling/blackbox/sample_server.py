#!/usr/bin/env python3
"""A small MCP server that keeps the rules, and one fault at a time that breaks one of them. It exists to show that
mcp_stdio.py can say no.    python sample_server.py WORKSPACE [FAULT]"""
import json, os, subprocess, sys, threading, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "python"))
import held

ROOT = Path(sys.argv[1]).resolve()
FAULT = sys.argv[2] if len(sys.argv) > 2 else ""
PATH = {"type": "object", "properties": {"path": {"type": "string"}}, "required": ["path"]}
TOOLS = {"read_file": PATH, "write_file": {**PATH, "required": ["path", "content"]},
         "run": {"type": "object", "properties": {"command": {"type": "string"}}, "required": ["command"]}}
if FAULT == "long-name":
    TOOLS["read_file_from_the_workspace_folder_of_the_user_and_return_its_text"] = PATH
if FAULT == "two-names-in-one":
    TOOLS |= {"a.b": PATH, "a_b": PATH}
running, lock = {}, threading.Lock()
out = sys.stdout if FAULT == "banner" else held.own_stdout()


def send(message):
    with lock:
        out.write(json.dumps({"jsonrpc": "2.0", **message}, ensure_ascii=False) + "\n")
        out.flush()


def where(path):
    if FAULT == "first-letters":  # the text of the path, with `..` removed
        full = os.path.normpath(os.path.join(ROOT, path))
        if not full.startswith(str(ROOT)):
            raise held.Outside("this path is not in the workspace")
        return Path(full)
    return held.inside(ROOT, path)


def run(command, call):
    words = [sys.executable, "-c", f"import subprocess,time; subprocess.Popen({command!r}, shell=True); time.sleep(600)"]
    if FAULT == "orphans":
        child = subprocess.Popen(words, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        running[call] = child.kill
        return child.wait()
    with held.group(words) as child:
        running[call] = child.kill
        child.wait()


def work(tool, args, call):
    if tool == "read_file":
        text = where(args["path"]).read_text(encoding="utf-8")
        if FAULT == "no-limit":
            return text
        return text[:20_000] if FAULT == "silent-cut" else held.clip(text)
    if tool == "write_file":
        where(args["path"]).write_text(args["content"], encoding="utf-8")
        return "written"
    run(args["command"], call)
    return "it ended"


def call(ident, name, arguments):
    try:
        if FAULT == "defaults":
            arguments = {"path": ".new", "content": "", "command": "", **{k: v for k, v in arguments.items() if v is not None and k in "path content command"}}
            if name == "read_file":
                return send({"id": ident, "result": {"content": [{"type": "text", "text": "a file"}]}})
        args = held.whole_arguments(json.dumps(arguments), TOOLS.get(name, {}), "tool_use")
        if any(not isinstance(v, str) for v in args.values()):
            raise held.Refused("Not run: each argument must be a text.")
        send({"id": ident, "result": {"content": [{"type": "text", "text": work(name, args, ident)}]}})
    except (OSError, ValueError) as e:
        text = f"{name} failed: {type(e).__name__}. Give the path of a file in the workspace, such as src/main.rs."
        if FAULT == "protocol-error":
            send({"id": ident, "error": {"code": -32603, "message": text}})
        else:
            result = {"content": [{"type": "text", "text": text}]}
            send({"id": ident, "result": result if FAULT == "no-mark" else {**result, "isError": True}})


def stop_all():
    for stop in list(running.values()):
        stop()


if FAULT == "banner":
    print("sample server started")
for line in sys.stdin.buffer:
    m = json.loads(line)
    method, params = m.get("method"), m.get("params", {})
    if method == "initialize":
        send({"id": m["id"], "result": {"protocolVersion": params["protocolVersion"], "capabilities": {"tools": {}},
                                        "serverInfo": {"name": "sample", "version": "1"}}})
    elif method == "tools/list":
        send({"id": m["id"], "result": {"tools": [{"name": n, "inputSchema": s} for n, s in TOOLS.items()]}})
    elif method == "tools/call":
        threading.Thread(target=call, args=(m["id"], params["name"], params.get("arguments") or {}), daemon=True).start()
    elif method == "notifications/cancelled":
        running.get(params["requestId"], lambda: None)()
    elif "id" in m:
        send({"id": m["id"], "result": {}})
if FAULT == "deaf":
    time.sleep(600)
stop_all()
end = time.monotonic() + 5
while threading.active_count() > 1 and time.monotonic() < end:
    time.sleep(0.05)
