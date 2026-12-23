+++
tag = "R:a-command-in-a-loop-eats-its-input"
title = "A command inside `while read` shares its standard input and can swallow the rest of the list"
error_class = "Calling `ssh`, `ffmpeg`, or anything else that reads standard input inside a `while read` loop, so it consumes the remaining lines and the loop ends after the first item, successfully"
home = { kind = "domain", name = "shell" }
created = "2026-12-21"
origin = "codified"
source = "ShellCheck SC2095; bash(1) 5.2, REDIRECTION -- read, and the examples run on bash 5.2.21, 2026-12-21"
status = { kind = "partial", by = "lint:SC2095 + lint:sg:loop-body-reads-stdin", uncovered = "whether a program of your own inside the loop reads its standard input", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the shell set. Reproduced: a three-line list with a `cat` in the body was processed for one line, with exit 0."
+++

The loop and every command in its body read the same descriptor. The first one that reads it wins.

* **Close it for the command**: `ssh -n host cmd`, `ffmpeg -nostdin`, or `cmd </dev/null` for
  anything else.
* **Or give the list a descriptor of its own**, which protects against every command in the body,
  including the one added next year:

```bash
while read -r -u 3 host; do
    ssh "$host" uptime
done 3< hosts.txt
```

* **Count.** Print how many items were processed and compare with how many there were. The symptom is
  "only the first host was updated", and the exit status is 0.
* **ShellCheck knows only a few commands by name.** A function or a script of yours that calls `ssh`
  is not flagged.
* **`read` needs `-r`**, or it eats backslashes, and `IFS=` in front when leading spaces matter. A last
  line with no newline is skipped unless the loop is `while read -r x || [ -n "$x" ]`.

Failure-mode check: **does anything in this body, or anything it calls, read standard input?**
