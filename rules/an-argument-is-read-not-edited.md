+++
tag = "R:an-argument-is-read-not-edited"
title = "Copy an object you were given before you change it, down to the part you change"
error_class = "Filling in defaults, adding a header or wrapping a field on the caller's own object, or keeping a reference to it, so that the caller's second use of it behaves differently and two users of it race"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits moby 9ebbf652bd; go 350118666d; go-redis 46ddf76; quic-go 5626d56b; fastify 5c081d4b; deno 3c5584106; vite b4bf59686; typeorm b8dbca51; socket.io a3961e05; urllib3 8afb98b; polars 3f58c8fc9; celery 028df35e -- read 2026-12-23"
status = { kind = "partial", by = "type:Deep + lint:eslint:no-param-reassign", uncovered = "whether a list method, a second name or Object.assign edits the argument, or a reference to it is kept", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Twelve projects in Go, JavaScript, Python and Rust had fixed it. In moby the second client built from one http.Client spoke cleartext to a TLS port."
+++

The first call works. The second one, with the same options object, gets what the first one left in it.

```js
header(name, value) { this.h[name] = value }            // keeps the caller's array
// later: this.h['set-cookie'].push(cookie)             // and grows it, on every request

header(name, value) { this.h[name] = Array.isArray(value) ? [...value] : value }
```

Three requests that shared one default array of one cookie left four cookies in it.

* **Put a default in a local variable**, not back into the options you were given.
* **Copy what you will change, and the level you change it at.** `{...opts}`, `dict.copy()`, `*cfg` in Go
  and `tls.Config.Clone()` are one level deep: the slice or the header map inside is still the caller's.
  Go's own `net/http` had that bug.
* **Copy what you keep.** If you read the object again later, on a reply or a retry, the caller may have
  changed it in between.
* **Sharing is normal**: a module-level default, one client for ten workers. A write then is a data race.
* **Where a function must change its argument, say so in the name**, and return nothing.
* **In Rust, take `&T` or an owned `T`** and the compiler holds this. An `Arc<Mutex<T>>` gives it away.
* **Test it**: call twice with one frozen or deeply compared object. `Object.freeze` is one level deep too.

Failure-mode check: **if the caller passes this same object again, or from two threads, what is different
the second time?**

Python's shared default value is `[R:a-default-argument-is-evaluated-once]`. How deep a copy goes is
`[R:a-copy-is-one-level-deep]`. The same from the owner's side, in Java, is
`[R:no-reference-to-internals-escapes]`.
