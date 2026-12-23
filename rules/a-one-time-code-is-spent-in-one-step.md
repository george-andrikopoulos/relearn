+++
tag = "R:a-one-time-code-is-spent-in-one-step"
title = "Spend a one-time code in the same step that accepts it"
error_class = "Checking that a code is valid and marking it used in a second step, or never marking it, so that two requests at once, or one replay, are both accepted"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits keycloak 11c147887a (CVE-2026-118030), 641c549949; dex da93fee; gitea f3bdcc58a, a5a323ccc; authelia 5d3e7a018 -- read 2026-12-23; extended from commits supabase auth bdbf01e; node-oidc-provider 9fec9d67, 5f95881a; better-auth 54c1b693c, read 2026-12-23"
status = { kind = "partial", by = "type:E0382 + type:TS2673 + pack-test:blackbox:a-one-time-code-is-spent-in-one-step", uncovered = "a store behind the type that reads first and deletes afterwards", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four identity servers had fixed it, for login codes, device codes, authorization codes and SAML assertions. Keycloak's repair was one line: return whether the update changed the row."
+++

A one-time password, an authorization code, a device code, a reset link and an invitation are all good for
one use. The proof of that use is a write, and only one request may win it.

```sql
-- wrong: SELECT the code, check it, then mark it used. Two requests pass the check.
DELETE FROM codes WHERE code_hash = ? AND expires_at > ? RETURNING user_id;
-- no row: refuse. It was used, it is too old, or it never existed.
```

* **Let one conditional write decide**: a `DELETE ... RETURNING`, an `UPDATE ... WHERE used_at IS NULL`,
  or a compare-and-swap of the counter. Count the rows, and refuse on zero.
* **Choose `UPDATE` where a second use must be recognised.** After a `DELETE` a used code and an invented
  one look the same. Keep the row until it expires, and the second use can end what the first one gave.
* **Issue the session after that write**, never before it or beside it.
* **Record the last accepted step of a time-based code.** It stays valid for its whole window, usually 30
  seconds and often more, so without a record it can be used again. Keep a record of used proofs as long as
  the proof is accepted, clock allowance included. node-oidc-provider and better-auth kept it too short.
* **Bring the code to one form before both checks.** In gitea a space around a used code made it look new.
* **Treat a second use as a signal.** For a refresh token, end the whole family (RFC 9700 4.14.2). A grace
  period for a client that asked twice is not in that RFC, and a thief can use it too, so keep it to seconds.
* **Limit the wrong tries.** Six digits are a million values: count the failures for each account (RFC 4226
  7.3), and store such a code under a keyed hash, since a plain one is searched at once.
* **Spend a mailed link on a POST.** Programs that scan mail open links. Show a page with a button.
* **Store a hash of the code**, with an expiry that is checked in the same statement.
* **Test it with many requests at once.** Exactly one may succeed. In SQLite, eight threads with one code:
  read-then-write accepted it more than once in 200 rounds of 200, and each single statement above never.

Failure-mode check: **if this request arrived twice in the same millisecond, which line refuses the
second?**

The database half is `[R:a-write-checks-how-many-rows-it-changed]`. Codes in OAuth also need
`[R:an-oauth-client-uses-pkce-and-exact-redirects]`.
