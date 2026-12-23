+++
tag = "R:an-ldap-bind-needs-a-password"
title = "Refuse an empty password before an LDAP bind"
error_class = "Passing an empty password to an LDAP bind and reading success as proof of the password, when the server has only accepted an anonymous connection"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits dex 6e3e174; vault 0699b2150; gitea f0a989c1d -- read 2026-12-23; RFC 4513 5.1.2"
status = { kind = "partial", by = "type:E0308 + pack-test:blackbox:an-ldap-bind-needs-a-password", uncovered = "another place in the program that binds", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed it. The example ran on OpenLDAP 2.6.13, with the option that permits it on and off."
+++

A bind with a name and no password is a legal request for an anonymous connection. Some servers grant it,
and the answer is "success".

```text
ldapwhoami -x -D uid=ann,dc=x -w wrong    ldap_bind: Invalid credentials (49)
ldapwhoami -x -D uid=ann,dc=x -w ""       anonymous      exit 0
```

The second line is the right user name, no password, and a success.

* **Refuse the empty password in the program, before the bind.** Then the server's settings do not matter.
* **Do not rely on the server.** OpenLDAP refuses this by default, and allowed it above with `allow
  bind_anon_dn`. You do not control the directory that a customer connects.
* **Check the text that will be sent**, after any trimming.
* **Refuse a failed search as well.** No entry, or more than one, is not a user.
* **Test it**: sign in as a real user with an empty password.

Failure-mode check: **which line refuses the empty password, and does it run before the bind?**

The search before the bind is `[R:text-in-an-ldap-filter-is-escaped]`.
