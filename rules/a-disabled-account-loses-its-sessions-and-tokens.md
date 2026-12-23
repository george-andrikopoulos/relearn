+++
tag = "R:a-disabled-account-loses-its-sessions-and-tokens"
title = "Disabling an account or changing its password ends every session and token it has"
error_class = "Changing the account and leaving the sessions, refresh tokens and API keys issued before, so a person who was removed, or a thief whose password was replaced, stays signed in"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits argo-cd 20ed703e0; authentik 7329df298, 5ebcd8342; zitadel 1494f91f8; grafana a3a7916597; gitea 688d4a1f7, c43eb7c33; vaultwarden 448e6ac, f1ff613; mastodon 844870273, 5fb1c3e93; better-auth 67743ed6e; immich 382481735 -- read 2026-12-23"
status = { kind = "partial", by = "pack-test:blackbox:a-disabled-account-loses-its-sessions-and-tokens", uncovered = "a kind of credential that the test does not name, and a token checked without the database", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Eight projects had fixed it, three of them twice: authentik, vaultwarden and mastodon. Gitea's second commit is the sign-in that enabled the account again, and better-auth made the end of the sessions and the new password one step. The query ran on SQLite 3.50.4."
+++

Sign-in checks the account. Every later request checks the session, and the session was made before the
change.

```sql
SELECT a.id FROM session s JOIN account a ON a.id = s.account_id
WHERE s.token = ?1 AND NOT a.disabled AND s.created_at >= a.valid_from;
```

With three sessions, one of a disabled account and one from before a password change, the plain lookup by
token found all three. This one found the third only.

* **Check the account at each use, not only at sign-in.** With the query above one update ends everything. A
  list of sessions to delete misses the one created meanwhile.
* **Set `valid_from` to now** when the password, the second factor or the e-mail address changes, and when
  the user asks to sign out everywhere.
* **Mind the clock's step.** With times in whole seconds, a session made in the same second as the change
  passed the query. A counter on the account, copied into each session and compared with `=`, has no such gap.
* **Test the session's own end too.** The query above leaves it out.
* **Count every credential the account can hold**: sessions, refresh tokens, OAuth grants, API keys, SSH
  keys, "remember this device" tokens. Two projects ended the sessions and forgot one of the others.
* **A token that is checked without the database lives until it expires.** Keep it to minutes, and check the
  account when it is refreshed.
* **Put it in the one function that changes the account.** One project did it in a single API method, and
  the other ways to delete the user did not.
* **A sign-in must not enable the account again.** One project's sign-in undid an administrator's decision.
* **After a password change, keep the current session only by giving it a new identifier.**

Failure-mode check: **an hour after I disable this account, which of its credentials still works?**

When to disable is `[R:a-grant-ends-when-its-reason-ends]`. The new identifier is
`[R:a-sign-in-starts-a-new-session]`.
