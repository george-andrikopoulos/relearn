+++
tag = "R:a-credential-stays-with-its-origin"
title = "When a redirect leaves the origin, leave the credentials behind"
error_class = "Following a redirect to another host, port or scheme with the request's tokens, cookies or key headers still attached, so that whoever controls the target of the redirect receives them"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits undici 874a2794; reqwest 03db63a; go 6783377295; aiohttp 8b10afd4, 420599a8; urllib3 adb358f, 01cd60b -- in JavaScript, Rust, Go and Python -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods + type:TS2353", uncovered = "code that makes its own HTTP client, or follows a redirect by hand", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five HTTP clients in four languages had fixed a leak of this kind, several of them more than once. With Node 24, fetch dropped Authorization and Cookie on a redirect to another port, and sent X-Api-Key on."
+++

A client that follows redirects sends your headers to an address that a server chose. Most clients
remove `Authorization` and `Cookie`. None of these removes a header with a name of your own.

What the second server received, after a redirect to another port of the same host:

| Client | `Authorization`, `Cookie` | `X-Api-Key` |
|---|---|---|
| Node 24 `fetch`, undici 8, axios 1.23, got 16, reqwest 0.13, curl 8.18 | removed | **sent** |
| requests 2.34, urllib3 2.8, aiohttp 3.14, httpx 0.29 when told to follow | removed | **sent** |
| Go 1.27 `net/http`, Python 3.14 `urllib.request`, node-fetch 3.3 | **sent** | **sent** |

* **Turn redirects off for calls that carry a secret.** An API seldom needs them: `redirect: 'manual'`,
  `CheckRedirect` with `http.ErrUseLastResponse`, `Policy::none()`, `allow_redirects=False`. Treat a
  3xx as an answer to look at.
* **If you must follow, compare the origin: scheme, host and port.** The same host on another port, or
  `http` after `https`, is another origin. aiohttp and reqwest had each missed one of them. Go compares
  the host name only, and lets a subdomain count as the same.
* **Once removed, keep it removed.** Go brought the header back at the second redirect in a chain.
* **Prefer `Authorization` to a header of your own**, since clients know to remove it.
* **Name your own headers where the client lets you**: `stripHeadersOnCrossOriginRedirect` in undici's
  redirect interceptor, `sensitiveHeaders` in axios. `set_sensitive` in reqwest only hides a value from logs.
* **Compare names without regard to case**, and in every form in which headers can be given.
* **Remember what is not a header**: a key in the URL, a client certificate, the proxy's password. After a
  307 or 308 the body is sent again, to the new origin too.
* **Test with two local servers on two ports**, and print what the second one received.

Failure-mode check: **if this server answered with a redirect to a host of its choice, which secret
would arrive there?**

The proxy form of "who am I talking to" is `[R:a-forwarded-address-is-a-claim]`.
