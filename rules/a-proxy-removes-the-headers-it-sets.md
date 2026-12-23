+++
tag = "R:a-proxy-removes-the-headers-it-sets"
title = "Delete a client's copy of every header your proxy sets, in every spelling"
error_class = "Adding an identity or forwarding header in a proxy without removing what the client sent under the same name or a look-alike, so the service behind it believes the client"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits traefik 61b5bc4a, 51f6b043, b386964a, 108a5264; caddy 09630fa5, 947087ca; authentik e9347e88e; oauth2-proxy 14fd934; haproxy 8e581c25e -- read 2026-12-23"
status = { kind = "partial", by = "lint:reverse-proxy-director-go + pack-test:blackbox:a-proxy-removes-the-headers-it-sets", uncovered = "a way to the service that goes round the proxy", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five projects had fixed it, traefik four times and caddy twice: each time for one more way in. The examples ran on Go's `httputil.ReverseProxy`, with a service that names headers as CGI does."
+++

The service behind the proxy trusts `X-Remote-User`. So it matters who else can write it.

```text
the client sends                      the service reads HTTP_X_REMOTE_USER
X-Remote-User: root                   ann          (the proxy set its own)
X_Remote_User: root                   ann, root    (another header until the names are changed)
Connection: X-Remote-User             nothing      (with Director: the proxy then deleted its own)
X-Remote-User: root, not signed in    root         (nothing to set, so nothing was removed)
```

* **Delete first, always, and then set.** Do it also for the request that has no user, and on the paths that
  skip sign-in.
* **Drop every header with an underscore in its name.** CGI, WSGI and PHP turn `-` and `_` into the same
  character. HAProxy and authentik drop them. Caddy found that a dot does it too.
* **Handle `Connection` before you set yours.** It names headers to remove, and it comes from the client. In
  Go use `Rewrite`, which does so. `Director` runs before the removal.
* **Compare names without regard to case**, also in a map that somebody filled directly.
* **Do it at the outer edge for every trusted name**, not only for those that this route uses.
* **Close the way round.** The service must be reachable only through the proxy.

Failure-mode check: **what does the service see if I send this header myself, in capitals, with underscores,
and signed out?**

The reading side is `[R:a-forwarded-address-is-a-claim]`.
