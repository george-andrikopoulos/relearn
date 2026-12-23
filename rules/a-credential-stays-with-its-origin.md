+++
tag = "R:a-credential-stays-with-its-origin"
title = "When a redirect leaves the origin, leave the credentials behind"
error_class = "Following a redirect to another host, port or scheme with the request's tokens, cookies or key headers still attached, so that whoever controls the target of the redirect receives them"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits undici 874a2794, 56c83883; reqwest 03db63a; go 6783377295; aiohttp 8b10afd4, 420599a8; urllib3 adb358f, 01cd60b -- in JavaScript, Rust, Go and Python -- read 2026-12-23"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five HTTP clients in four languages had fixed a leak of this kind, several of them more than once. With Node 24, fetch dropped Authorization and Cookie on a redirect to another port, and sent X-Api-Key on."
+++

A client that follows redirects sends your headers to an address that a server chose. Good clients
remove the credentials they know. They do not know yours.

| Header, on a redirect to another origin | Node 24 `fetch` |
|---|---|
| `Authorization`, `Cookie` | removed |
| `X-Api-Key`, or any name of your own | **sent** |

* **Turn redirects off for calls that carry a secret.** An API seldom needs them: `redirect: 'manual'`,
  `CheckRedirect` with `http.ErrUseLastResponse`, `Policy::none()`, `allow_redirects=False`. Treat a
  3xx as an answer to look at.
* **If you must follow, compare the origin: scheme, host and port.** The same host on another port, or
  `http` after `https`, is another origin. aiohttp and reqwest had each missed one of them.
* **Once removed, keep it removed.** Go brought the header back at the second redirect in a chain.
* **Prefer `Authorization` to a header of your own**, since clients know to remove it.
* **Compare names without regard to case**, and in every form in which headers can be given.
* **Remember what is not a header**: a key in the URL, a client certificate, the proxy's password, the
  body of a 307 or 308.
* **Test with two local servers on two ports**, and print what the second one received.

Failure-mode check: **if this server answered with a redirect to a host of its choice, which secret
would arrive there?**

The proxy form of "who am I talking to" is `[R:a-forwarded-address-is-a-claim]`.
