+++
tag = "R:text-in-an-ldap-filter-is-escaped"
title = "Escape a value for the place in LDAP where it goes: a filter, a name, or neither"
error_class = "Putting a user's text into an LDAP filter as it is, or with the escaping of a distinguished name, so `*` and brackets change which entry is found"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits gitea 6efbe4943; keycloak c8009b4627; authentik a1076d784; dex 3705207, for the password; metabase 51bb58265c and vault eadbe9650, for a name -- read 2026-12-23; RFC 4514 2.4; RFC 4515 3"
status = { kind = "partial", by = "type:E0423 + lint:ldap-filter-from-text-go + pack-test:blackbox:text-in-an-ldap-filter-is-escaped + lint:ldap-filter-from-text-py", uncovered = "a filter whose text comes from the configuration", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed it: gitea, keycloak and authentik. authelia 47b34b402 is the mistake and not a repair: it put the escaping of a name into a filter. dex had escaped the password too, and metabase and vault repaired the escaping of a name. The example ran on OpenLDAP 2.6.13."
+++

A filter is a small language. The user name is data inside it, as in SQL, but there are no parameters.

```text
(uid=*)               finds ann and bob
(uid=\2a)             finds nobody: it means a user whose name is an asterisk
(cn=Ann (Ops))        Bad search filter (-7)
(cn=Ann \28Ops\29)    finds ann
```

* **In a filter, use the library's filter escape**: `ldap.EscapeFilter` in Go, `escape_filter_chars` in
  python-ldap. It writes `*`, `(`, `)`, `\` and the zero byte as `\2a`, `\28`, `\29`, `\5c` and `\00`.
* **In a distinguished name, use the other one.** There the special characters are `,`, `+`, `"`, `\`, `<`,
  `>` and `;`, the zero byte, a space or `#` at the beginning, and a space at the end. One project used these
  in a filter, and `*` passed.
* **Escape the password for neither.** It is a field of the bind request. Escaping it locked out the users
  with a special character in theirs.
* **Escape values that come from the directory too.** A group's name can contain brackets.
* **Then require exactly one entry**, and bind as that entry's own name.

Failure-mode check: **what does this search find for a user named `*`?**

The rule for SQL is `[R:a-value-is-bound-never-spliced]`.
