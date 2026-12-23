+++
tag = "R:a-started-process-is-waited-for"
title = "Wait for every process that you start, once, and only after you have read its output"
error_class = "Starting a command and never calling Wait, or calling Wait while its pipe is still being read, so that dead processes stay in the process table or the output is cut"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits kopia 35a69db; rclone ee92673e1; navidrome e6d717c; zellij 19c15917; ripgrep 5af7707 -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearnvet/startwait", uncovered = "reading the pipe before Wait, a path that never reaches Wait, and a command in an exported field", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three Go projects and two Rust projects had left finished processes behind. The first repair in one of them called Wait in a goroutine while the output was still read; in a trial of that form a late reader got 0 of 60000 bytes."
+++

A finished process stays in the table until its parent asks for the result. Killing it does not ask.

```go
cmd := exec.CommandContext(ctx, "ffmpeg", args...)
out, err := cmd.StdoutPipe()
if err != nil { return err }
if err := cmd.Start(); err != nil { return err }
stop := context.AfterFunc(ctx, func() { out.Close() })   // a grandchild may still hold the pipe
defer stop()

_, copyErr := io.Copy(w, out)             // first read to the end
if copyErr != nil { cancel() }            // the reader gave up: end the process
return errors.Join(copyErr, cmd.Wait())   // then wait, on every path
```

* **Prefer `Run` or `Output`.** They start, read and wait.
* **After `Kill`, call `Wait` as well.** On Linux the process was `Z` (zombie) until `Wait` ran.
* **Read before you wait.** `Wait` closes the pipe. With `go cmd.Wait()` right after `Start`, a reader that came
  20 ms late got `file already closed` and no bytes. In the right order it got all 60000.
* **Call it once.** The second call is an error. If two places may need the result, use `sync.OnceValue`.
* **With `StdoutPipe`, close the pipe yourself when the context ends.** `WaitDelay` does not help your own read:
  with a limit of 200 ms and a `WaitDelay` of 300 ms, `io.Copy` went on for 3 s, as long as a grandchild lived.
  With the `AfterFunc` it ended after 200 ms.
* **Set `WaitDelay` when the output goes to a buffer.** A child of the killed process can keep the pipe open.
  With a limit of 100 ms, `Run` came back after 3 s, and with `WaitDelay` of 200 ms after 0.3 s.
* **Close must reach the process also when closing the connection failed.** kopia returned early there.
* **Return what `Wait` says.** The exit status is the only sign that the output is complete.

All of this was run on Linux with Go 1.27 and `sh` in the place of `ffmpeg`. In the sketch, `cancel` belongs to
the `ctx` given to `CommandContext`.

Failure-mode check, for each `Start`: **which line waits, does every path reach it, and has the pipe been read
by then?**

Rust's `Child` is the same: dropping it neither ends the process nor waits for it.
