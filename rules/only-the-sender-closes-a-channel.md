+++
tag = "R:only-the-sender-closes-a-channel"
title = "Only the sender closes a channel, once; know which channel operations block forever and which panic"
error_class = "Closing a channel from the receiving side or from more than one sender, so a later send or a second close panics; leaving a channel unclosed that a receiver ranges over, so the receiver blocks forever; sending on a nil or unbuffered channel nobody reads; or using a buffered channel's size to paper over a missing receiver -- so a goroutine deadlocks or the process panics under a timing nobody tested"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
source = "Commits moby fb0f15c89a, f138a5bba9; minio 7fd76dbb; traefik 09d5f597; prometheus 240ced237 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:held.Produce + type:receive-only-channel + lint:relearnvet/rawclose", uncovered = "a reader that leaves early without an error, and a closed channel read without ok", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Channel operations have five outcomes -- proceed, block, block forever, return a zero value, panic -- chosen by state that is not visible at the call site, and the wrong one only appears under the interleaving that tests rarely produce."
+++

| Operation | nil channel | open | closed |
|---|---|---|---|
| send | blocks forever | blocks until received or buffered | **panics** |
| receive | blocks forever | blocks until sent | zero value, `ok == false` |
| close | **panics** | closes | **panics** |

* **The sender closes, exactly once**, and only to tell receivers no more values will come. A
  receiver never closes. With several senders, a coordinator closes after all have finished:
  `wg.Wait(); close(ch)`.
* **If you cannot wait for every sender, never close the data channel.** Close a separate `done`
  channel, and send with `select { case ch <- v: case <-done: }`. An open channel that nobody holds
  is collected like any other value. containerd (1dcd765fa) and NATS (698c76e9) both closed at
  shutdown, panicked on a late send, and fixed it by removing the close.
* **A channel ranged over must be closed**, or the `range` never ends.
* **Receive with `v, ok := <-ch`** where a closed channel is possible; a closed channel delivers
  zero values forever, which look like data.
* **A buffer is a capacity decision, not a fix.** Size 1 for a single result that must not
  block its sender; otherwise unbuffered, or a bound you can justify. Growing a buffer to stop a
  deadlock moves it to the day the buffer fills.
* **Make `Close` safe to call twice** with `sync.Once`. Teardown is retried after a partial failure, and
  the second `close(ch)` panics. moby, minio and traefik each had this.
* **When a channel is closed, `return` or use a label.** A `break` inside `select` leaves only the
  `select`, and the loop then spins on zero values (prometheus 240ced237, moby f138a5bba9). The general rule is
  `[R:a-loop-exit-names-what-it-leaves]`.
* **A nil channel disables a `select` case** — useful deliberately, a hang accidentally.
* **Every blocking send or receive has an exit**: a `select` that also watches `ctx.Done()`
  (`[R:a-context-is-passed-and-honoured]`).
* **A `select` with a `default` in a loop is a busy-wait** that burns a core.

Failure-mode check, for every channel: **who closes it, and what happens to each goroutine
blocked on it if the other side has already gone?**
