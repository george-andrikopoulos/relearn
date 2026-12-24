+++
tag = "R:a-stopped-command-takes-its-children"
title = "Stop a command by stopping its whole process group"
error_class = "Killing only the process that was started when a command is cancelled or times out, so the programs it started run on with nobody to stop them"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits block/goose 5be3f8d3d; openai-agents-python 53cf9661; gemini-cli 5e2f62e77; litellm 99824533ff; rust-sdk 64995cc; mcp-atlassian f73d8d4, for the closed standard input -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::command::Group + pack-property:test_a_stop_reaches_the_grandchild + pack-test:mcp_stdio:a_stop_reaches_the_children", uncovered = "whether a child that left the group, or work given to a service, is stopped", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five projects had fixed it. A sixth, mcp-atlassian, had a server that did not end when its client did. The example ran on Linux with Python 3."
+++

A tool that runs a command starts a shell, and the shell starts the program. Killing the shell stops the one
part that did no work.

```python
cmd = "sleep 987 & sleep 987; true"
p = subprocess.Popen(["sh", "-c", cmd]);  p.kill();  p.wait()                       # 2 sleeps still run

p = subprocess.Popen(["sh", "-c", cmd], start_new_session=True)
os.killpg(p.pid, signal.SIGKILL);  p.wait()                                         # none
```

* **Start each command in its own group, and signal the group.** On Windows, put it in a job object.
* **A child that calls `setsid` leaves the group**, and it ran on after the example's second form. A container
  or a control group holds it too.
* **Ask first, then insist**: SIGTERM, a short wait, SIGKILL.
* **Wait for the process after killing it**, or it stays as a zombie until you exit.
* **Treat a closed standard input as the order to stop**, in a server that a client starts. When the client
  dies nothing else tells it. Linux has `PR_SET_PDEATHSIG` as a second line.
* **Do the same on every way out**: cancelled, timed out, disconnected, and the program's own exit.
* **Do not wait for the output to end after the kill.** A surviving child holds the pipe open.

Failure-mode check: **after I cancel this command, what does the process list show?**

The limit on time itself is in `[R:subprocess-run-checks-its-exit]`.
