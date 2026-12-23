+++
tag = "R:text-in-an-ldap-filter-is-escaped"
title = "Escape a value for the place in LDAP where it goes: a filter, a name, or neither"
error_class = "Putting a user's text into an LDAP filter as it is, or with the escaping of a distinguished name, so `*` and brackets change which entry is found"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits dex ae4c32b, 3705207; gitea 6efbe4943; keycloak c8009b4627; authentik a1076d784; metabase 51bb58265c; authelia 47b34b402; vault eadbe9650 -- read 2026-12-23"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Seven projects had fixed it: some had no escaping, some too little, authelia had the escaping of a name, and dex had later escaped the password too. The example ran on OpenLDAP 2.6.13."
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
  `>`, `;` and `=`. One project used these in a filter, and `*` passed.
* **Escape the password for neither.** It is a field of the bind request. Escaping it locked out the users
  with a special character in theirs.
* **Escape values that come from the directory too.** A group's name can contain brackets.
* **Then require exactly one entry**, and bind as that entry's own name.

Failure-mode check: **what does this search find for a user named `*`?**

The rule for SQL is `[R:a-value-is-bound-never-spliced]`.
