#!/usr/bin/env python3
"""rattle_build.py LOG TARGET...   Builds the targets once and prints `P TARGET` or `R TARGET` for each.

Bazel's exit status covers the whole build, and its text can be cut; this reads its event file.
BAZEL names the program, BAZEL_FLAGS adds options. 0 every target has an answer / 2 one has none.
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile


def build(log, targets):
    with tempfile.TemporaryDirectory() as d:
        events = pathlib.Path(d, "events.json")
        cmd = [os.environ.get("BAZEL", "bazel"), "build", "--keep_going", f"--build_event_json_file={events}"]
        with open(log, "w", encoding="utf-8") as out:
            subprocess.run([*cmd, *os.environ.get("BAZEL_FLAGS", "").split(), *targets], stdout=out, stderr=subprocess.STDOUT, check=False)
        verdicts = {}
        for line in events.read_text(encoding="utf-8").splitlines() if events.exists() else []:
            e = json.loads(line)
            label = e.get("id", {}).get("targetCompleted", {}).get("label")
            if label:
                verdicts[label.removeprefix("@@")] = e.get("completed", {}).get("success", False)
    return verdicts


if __name__ == "__main__":
    got = build(sys.argv[1], sys.argv[2:])
    for t in sys.argv[2:]:
        print("?" if t not in got else "P" if got[t] else "R", t)
    sys.exit(0 if got and all(t in got for t in sys.argv[2:]) else 2)
