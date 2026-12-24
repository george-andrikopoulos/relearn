#!/usr/bin/env python3
"""stack-chain.py DIR [LIMIT]   The deepest chain of calls inside a module, in bytes of stack. Default limit 2048.

Build the module with gcc and  KCFLAGS=-fcallgraph-info=su  first: it writes a .ci file beside each object.
0 below the limit / 1 a chain is over it, calls itself, or has a frame of unknown size / 2 no .ci file.
Calls through a pointer and the frames of the kernel's own functions are not counted: leave room for them.
[R:a-large-local-does-not-fit-the-kernel-stack]
"""
import pathlib
import re
import sys

root, limit = pathlib.Path(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 2048
size, calls, bad, unknown = {}, {}, [], set()
for f in root.rglob("*.ci"):
    if f.name.endswith(".mod.ci"):
        continue
    text = f.read_text(encoding="utf-8", errors="replace")
    for title, n, kind in re.findall(r'node: \{ title: "([^"]+)" label: "[^"]*?\\n(\d+) bytes \(([^)]*)\)', text):
        size[title] = int(n)
        if kind == "dynamic":
            unknown.add(title)
    for a, b in re.findall(r'edge: \{ sourcename: "([^"]+)" targetname: "([^"]+)"', text):
        calls.setdefault(a, set()).add(b)
if not size:
    print("stack-chain: no .ci file with sizes; build with gcc and KCFLAGS=-fcallgraph-info=su", file=sys.stderr)
    sys.exit(2)
short = lambda t: t.rsplit(":", 1)[-1]
best, cycles = {}, set()


def deepest(t, path):
    if t in path:
        cycles.add(" > ".join(map(short, path[path.index(t):] + [t])))
        return 0, []
    if t not in best:
        n, chain = max((deepest(c, path + [t]) for c in sorted(calls.get(t, ())) if c in size), default=(0, []))
        best[t] = size[t] + n, [t, *chain]
    return best[t]


sys.setrecursionlimit(10000)
top = max((deepest(t, []) for t in sorted(size)), default=(0, []))
if top[0] > limit:
    bad.append(f"{top[0]} bytes, more than {limit}: " + " > ".join(f"{short(t)} {size[t]}" for t in top[1]))
bad += [f"calls itself, so its depth has no limit here: {c}" for c in sorted(cycles)]
bad += [f"{short(t)} has a frame whose size is known only at run time" for t in sorted(unknown)]
print("\n".join(f"stack-chain: {b}" for b in bad), end="\n" if bad else "")
sys.exit(1 if bad else 0)
