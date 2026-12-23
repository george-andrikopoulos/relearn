+++
tag = "R:an-error-event-needs-a-listener"
title = "An error event with no listener is thrown and ends the process, and a try around pipe does not catch it"
error_class = "Creating a stream, socket, server or child process with no `error` listener, or joining streams with `.pipe()` inside a `try`, so that a missing file or a reset connection is thrown later, outside the `try`, and ends a server that was handling other requests"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/emitter-has-error-listener + pack-test:lib/owned.ts", uncovered = "an emitter that is returned at once, or made by a function of a package", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, `emit(\"error\")` with no listener threw, and piping from a missing file inside a `try` passed the `catch` and ended the process with code 1, while `pipeline` rejected with ENOENT."
+++

Node's emitters report failure as an event. With nobody listening for `error`, the event is thrown, and
by then the `try` that started the work has ended.

```js
try { createReadStream(path).pipe(res); } catch { /* never runs for a missing file */ }

import { pipeline } from "node:stream/promises";
await pipeline(createReadStream(path), createGzip(), res);   // rejects, and closes all three
```

* **Join streams with `pipeline`**, never `.pipe()`. `.pipe()` passes data on and not errors, and it
  leaves the other streams open when one fails.
* **Give every long-lived emitter an `error` listener** where it is created: server, socket, database
  client, child process, worker.
* **A child process fails in two ways**: `error` when it could not start, and a non-zero code in
  `close` when it did. Handle both.
* **Do not carry on after `uncaughtException`.** Use it to log and exit, and let a supervisor restart
  the process, because its state is unknown.
* **Respect the pressure**: `write()` returning `false` asks you to wait for `drain`, and `pipeline`
  does it for you.

A rejected promise has the same fate (`[R:every-promise-is-awaited-or-handled]`).

Failure-mode check, for each emitter created: **if it fails one second from now, which line runs?**
