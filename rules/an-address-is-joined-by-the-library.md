+++
tag = "R:an-address-is-joined-by-the-library"
title = "Join a host and a port with net.JoinHostPort, because an IPv6 address contains colons"
error_class = "Building an address with host + a colon + port, or splitting it at a colon, so that every IPv6 host gives an address that cannot be dialled or parsed"
home = { kind = "domain", name = "go-service" }
created = "2026-12-23"
origin = "codified"
source = "Commits weaviate aeaada8e; alertmanager f0be65e5; hugo 61e3122e; zed 7cca7bc6d -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearnvet/hostjoin + lint:govet/hostport + lint:nosprintfhostport", uncovered = "an address split at a colon by hand, and a host whose variable name does not say so", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three Go projects and one Rust project had fixed it. Tests with a name or an IPv4 address pass, so it is found by the first user with an IPv6 network."
+++

```go
addr := host + ":" + port                 // "2001:db8::1:80"
net.Dial("tcp", addr)                     // address 2001:db8::1:80: too many colons in address

addr = net.JoinHostPort(host, port)       // "[2001:db8::1]:80"; "example.com:80" stays as it is
```

Both were run on Go 1.27. `url.Parse` refuses the first form as well, with `invalid port`.

* **Join with `net.JoinHostPort`, split with `net.SplitHostPort`.** For an address that is already a number
  use `netip.AddrPort`, whose `String` adds the brackets.
* **Keep the host without brackets inside the program.** `JoinHostPort` does not look for them:
  `[2001:db8::1]` becomes `[[2001:db8::1]]:80`. From a URL take `u.Hostname()` and `u.Port()`, not `u.Host`.
* **Put the result in `url.URL{Host: ...}`, not after `"http://"`.** With a zone, `fe80::1%eth0`, the joined
  text did not parse: `invalid URL escape`. `URL.String` writes the `%25` that it needs.
* **Say what happens when there is no port.** `SplitHostPort("example.com")` is an error, not a host with an
  empty port.
* **Look at text built for other programs**: a flag for `ssh`, a link in a page, a config file. No type
  checks them.
* **`go vet` reports `Sprintf("%s:%d", host, port)`** when the text goes to `net.Dial` in the same function. It
  said nothing for `host + ":80"`, for the same `Sprintf` written inside a call of `net.DialTimeout`, or when
  another function made the call.
* **Put `::1` in the table of every test that has a host.**

Failure-mode check: **what does this line make of the host `::1`?**
