+++
tag = "R:a-failed-step-releases-what-came-before"
title = "A function that fails half-way releases what it acquired, until the moment it hands it on"
error_class = "Acquiring a file, connection, mount or goroutine and then returning early from a later step that fails, so that nobody holds the thing and nobody can release it, and each failed attempt leaks one more"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits caddy 0bbda5c7; containerd a88ce40fd, 2b2b80f55, 9dfbcbbc4, f012617ed; etcd 702fd61ff; nats-server 0a497967; prometheus f31ada2a0 -- read 2026-12-23"
status = { kind = "partial", by = "type:held.Build + lint:relearnvet/leakonerror + pack-test:heldtest.EachStepFails", uncovered = "the release of what has no Close method, such as a goroutine or a map entry, and an Undo.Add that is missing", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five of the six Go projects had fixed it. With Go 1.27.5, the first form below left one connection open after a refused handshake, and the second left none."
+++

A constructor often acquires one thing and then does something else that can fail. A plain
`defer c.Close()` is wrong there, because on success the caller needs the thing open. So the early
return is written without it, and leaks.

```go
func open(addr string) (_ *Conn, err error) {
    c, err := dial(addr)
    if err != nil { return nil, err }
    defer func() {
        if err != nil { c.Close() }        // only on failure
    }()
    if err := handshake(c); err != nil {
        return nil, err                    // sets the named result, so c is closed
    }
    return c, nil                          // handed on: the caller closes it now
}
```

* **Write the failure release on the line after the acquire**, as a `defer` that reads a named error
  result. It then covers every later `return`, with the ones added next year. A panic leaves the error nil, so
  this does not close: where a caller recovers, release on a flag that only success sets.
* **Name the error result.** Without a name the `defer` reads a local variable that the `return` never
  set.
* **Say where ownership moves.** Where success is not the end of the function, use a flag such as
  `keep := false`, and set it on the line that hands the thing on.
* **Count a started goroutine as acquired.** So is a lock, a temporary file, a map entry or a
  reference count. In containerd a failed exec left its sender goroutine blocked for good, one for
  each attempt.
* **Give the release a live context** if it needs one
  (`[R:a-context-is-passed-and-honoured]`).
* **If the release fails too, record that.** Do not mark the thing as gone when it may still be there.
* **Test the failure.** Make each step fail in turn and count what is still open.

Failure-mode check, for each `return` between an acquire and the hand-over: **what is open here, and
who can still close it?**

`[R:defer-runs-when-the-function-returns]` is the case where the function keeps the thing to itself.
`[R:init-unwinds-in-reverse-what-it-did]` is the kernel-module form.
