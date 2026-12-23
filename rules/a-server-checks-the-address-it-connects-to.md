+++
tag = "R:a-server-checks-the-address-it-connects-to"
title = "Before a server fetches an address from a user, check the address it connects to"
error_class = "Comparing the host name of a user-supplied URL with a list of forbidden names, so that another spelling, a DNS name or a redirect makes the server call its own network"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits gitea f69e15afe, 97078b96c, 9e84deb96; mattermost 5d787969c; cal.com ad791f8ea; better-auth e64ff720f, 9247cb852; casdoor 128e73b6, 5734a7ed; directus 3c7f0e799 -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_methods + lint:fetch-of-request-value-js + pack-test:blackbox:a-server-checks-the-address-it-connects-to", uncovered = "an address read from the database and fetched with another client", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. Casdoor had had no check at all, and cal.com's repair only made its list of names longer. The list of names below was run against a local server on Node 24 with undici 8.14.1, and so was the check that replaced it."
+++

A webhook, a picture by address, a feed or an import makes your server a client. From where it stands it
can reach `localhost`, the private network and the cloud's metadata service.

A list of forbidden host names (`localhost`, `127.0.0.1`) let all of these reach the machine itself:

```text
http://localhost./            a dot at the end
http://[::ffff:127.0.0.1]/    IPv4 written as IPv6
http://[::]/                  the unspecified address
http://localtest.me/          a public name that resolves to 127.0.0.1
```

* **Check the IP address at the moment of connecting**, in the resolver hook of the HTTP client: the
  `lookup` option in Node, `Dialer.Control` in Go. A check before the request can get another answer from
  DNS than the request does.
* **Check a literal address as well.** Node does not call `lookup` for `http://127.0.0.1/`, so the hook alone
  lets it through.
* **Refuse by range, and in both families**: loopback, private, link-local, shared (100.64.0.0/10),
  multicast and unspecified. Use a library type for it, such as `net.BlockList`, which also reads
  `::ffff:127.0.0.1`. It does not read the IPv4 address in `64:ff9b::7f00:1` or `2002:7f00:1::`, so refuse
  `64:ff9b::/96` and `2002::/16` too.
* **Behind an HTTP proxy, check in the proxy.** The hook in your process sees only the proxy's own name.
* **Check every redirect**, or follow none. A check that runs at each connection does it by itself.
* **Where the partners are known, allow those and refuse the rest.** That list is short and stays true.
* **Give this client nothing of yours**: no cookies, no internal headers, a short limit for time and size.
* **Do not send the answer or the error back in full.** The difference between "refused" and "timed out"
  is a map of your network.
* **Put a firewall behind it.** A service that fetches for users needs no route to the metadata address.

Failure-mode check: **if this name resolves to 127.0.0.1, or redirects there, which line refuses it?**

Credentials on a redirect are `[R:a-credential-stays-with-its-origin]`. Limits are
`[R:every-request-has-a-limit]`.
