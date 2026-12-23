+++
tag = "R:a-forwarded-address-is-a-claim"
title = "Headers such as X-Forwarded-For are claims, believed only when your own proxy wrote them"
error_class = "Reading the client's address, scheme or host from `X-Forwarded-For`, `X-Forwarded-Proto` or `Host` for rate limits, allowlists, audit logs or links, when anyone who sends the request can write them"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
source = "Commits hono 41adbf5 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:E0423 + lint:forwarded-header-read-js + pack-test:blackbox:a-forwarded-address-is-a-claim", uncovered = "links and logs that use the `Host` header, and a wrong list of proxies", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. Any client can send the header, so its value proves nothing by itself."
+++

A header is text from whoever is at the other end. `X-Forwarded-For: 127.0.0.1` costs an attacker
nothing, and defeats an allowlist that believes it.

* **Trust it only if the connection itself comes from your proxy.** Compare the peer's address with a
  configured list, and ignore the header otherwise.
* **Count from the right.** Each proxy appends the address that it saw, so with one trusted proxy the
  last entry is true and everything before it is a claim. The first entry is the easiest to forge. Hono
  took the first one behind an AWS load balancer, which appends.
* **Have the proxy overwrite the header, not append**, where it is the only one, and make sure that
  the service cannot be reached around it.
* **Make the two different types**: `PeerAddr` from the socket, `ClientAddr` from a function that has
  checked the peer. Rate limits and logs take the second.
* **Build links from a configured address, never from `Host`.** A password-reset mail built from it
  sends the token to whoever wrote the header.
* **An address is not an identity.** Many users share one, and one user has many. It is good for
  limits, and not for access.
* **A header that carries a user name from an identity proxy** is the same claim with more at stake.
  Verify the signed form that the proxy offers. The proxy's own part is
  `[R:a-proxy-removes-the-headers-it-sets]`.

Failure-mode check, for each header read: **what happens if I send it myself with curl?**
