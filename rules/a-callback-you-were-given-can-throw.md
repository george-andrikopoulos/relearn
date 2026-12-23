+++
tag = "R:a-callback-you-were-given-can-throw"
title = "Finish your own bookkeeping before you call a function you were given, and catch what it throws"
error_class = "Calling a user's handler in the middle of your own steps, so that an exception in it leaves a request pending, stops a socket from reading, or ends the whole process"
home = { kind = "domain", name = "javascript" }
created = "2026-12-23"
origin = "codified"
source = "Commits trpc 33ee2ba5, 296b6e47, 8ff8793e; socket.io 2403b880; undici ff68e0b7; hono 5e5b83d; and in Java resilience4j 2f3d998c -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearn/callback-last + pack-property:guarded-handler-never-throws", uncovered = "a handler whose name the lint does not know, and your own steps in a caller further out", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Three JavaScript projects and one in Java had fixed it, trpc in three places in one month. In a small client a handler that threw left the caller waiting for ever; with the bookkeeping first, the caller had its answer and the error was still reported."
+++

A handler belongs to someone else. If it throws, the exception comes up through your code, and your
remaining lines do not run.

```js
// wrong: a throw in onMessage leaves the request pending for ever
onMessage(msg); pending.get(id)?.resolve(msg); pending.delete(id);

// right
pending.get(id)?.resolve(msg); pending.delete(id);
try { onMessage(msg); } catch (err) { reportError(err); }
```

* **Do your own steps first, call out last.** One step waits: say that a queue message is done only after its
  handler has succeeded, or a failure loses the message.
* **Do not swallow the error, and do not mistake it for your own.** socket.io caught it together with its
  decoder's errors, and dropped the connection. Report it: `reportError(err)` in a browser, or
  `queueMicrotask(() => { throw err; })` in Node, which has no `reportError`. That ends the process unless it
  has an `uncaughtException` handler, so a server passes the error to its logger.
* **An `async` handler fails later**, as a promise nobody holds. When it may be either, use
  `Promise.resolve().then(() => handler(msg)).catch(report)`.
* **Guard the handlers of errors too**: `onError`, an error formatter, a logger. In trpc a formatter that
  could not encode its result ended the server.
* **Call each handler once.** Clear the reference before the call, or keep a `done` flag.
* **One listener must not stop the next.** Catch inside the loop, not around it. In hono a throwing abort
  listener also skipped the built-in one that closes the stream.
* **Test with a handler that throws and one that rejects**, then send a normal message.

Failure-mode check, for each function you were given: **if it threw here, which of my lines would never
run?**

`[R:every-promise-is-awaited-or-handled]` covers your own promises. `[R:only-your-own-code-runs-under-a-lock]` is
the same distrust, for locks.
