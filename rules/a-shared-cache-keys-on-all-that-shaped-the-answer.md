+++
tag = "R:a-shared-cache-keys-on-all-that-shaped-the-answer"
title = "A shared cache keys on everything that shaped the answer, and never stores one that is personal"
error_class = "Storing a response under its URL although a cookie, a header, the host or the language also decided its content, so that one visitor receives the page, or the session, of another"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits undici cb75bbb3, 26c42c25, 270a8639; django 6e365f8d01, c0b7e5e4e4; netty f4081c5e9; deno 74ddcdd4e -- two of them with CVE numbers -- read 2026-12-23; extended from commits hono 568c2ec; directus 9b82d1284; next.js 7bb8889792, read 2026-12-23"
status = { kind = "partial", by = "type:E0061 + pack-test:blackbox:a-shared-cache-keys-on-all-that-shaped-the-answer", uncovered = "a header that was read and not named, and cache rules set in the proxy", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed a cache that could give one client the answer meant for another. In undici and Django a new session cookie could be stored and served again."
+++

A cache answers the question "is this the same request?" with a key. Whatever changed the answer and is
not in the key makes two different requests look the same.

```http
Cache-Control: private, no-store      personal: a page for one signed-in user
Vary: Origin, Accept-Encoding         shared: these headers changed the answer
```

* **Mark a personal answer `private` or `no-store`** at the place that knows who is signed in. Make it the
  default for every route behind a login.
* **Do not count on the cache to see that a request was personal.** No cache keys on `Cookie` by itself.
  With `max-age=60` and no `private`, nginx 1.28 and undici 8 gave Alice's page to Bob. For a request with
  `Authorization`, nginx did the same. RFC 9111 3.5 forbids it unless the answer says `public`,
  `s-maxage` or `must-revalidate`, so those words on a personal answer share it.
* **Never store an answer that sets a cookie**, in a shared cache, whatever its other headers say.
  RFC 9111 7.3 lets a cache do it, so mark such an answer `private` or `no-store` yourself.
* **Name in `Vary` each request header that you read** to build the answer: `Origin`, `Accept-Language`,
  `Accept-Encoding`. Do it on every branch. Netty had left it out on one of three.
* **Do not build a stored answer from a header that is not in the key.** One request with a false
  `X-Forwarded-Host` then puts its link in everyone's page.
* **In a server process, undici's cache of type `private` is shared** by all the users you fetch for.
* **In a cache of your own, list the inputs and put each in the key**: method, host, path, query, user or
  tenant, language, version. A missing header and an empty one are two values.
* **Join the parts so that they cannot run together.** `"a" + "bc"` and `"ab" + "c"` are one key. Use a
  tuple or a separator that cannot occur.
* **Do not cache a failure as if it were the answer.** An outage of a second then lasts as long as the
  entry.
* **Test with two users**: ask as the first, ask as the second, and compare.

Failure-mode check: **which input could I change that changes the answer and not the key?**

What a cross-origin grant must say is `[R:a-cross-origin-grant-names-its-origins]`.
