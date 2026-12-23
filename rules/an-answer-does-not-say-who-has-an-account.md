+++
tag = "R:an-answer-does-not-say-who-has-an-account"
title = "Answer the same, in the same time, whether or not the account exists"
error_class = "Returning sooner, or with another status or text, when no such account exists, so anybody can learn from the sign-in or reset page who has one"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits keycloak 72baa368c1, a46b9453ec; authelia e95c6a294, 9a8c6602d; better-auth caf9ceeea; vaultwarden 88bea44; gitea 2cb5ec598; discourse 5b9da3ab3b -- read 2026-12-23"
status = { kind = "partial", by = "pack-test:blackbox:an-answer-does-not-say-who-has-an-account", uncovered = "a page that the test does not name, and a difference too small for a stopwatch", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Six projects had fixed it, two of them twice. The timing ran on Node 24 with scrypt at N = 32768."
+++

The words "wrong user name or password" are the same for both. The time is not: a password hash is slow on
purpose, and it is skipped when there is nobody to check.

```js
const account = users.get(name);
if (!account) return false;                        // 0.02 ms, and 105 ms for a real account

const a = users.get(name) ?? nobody;               // nobody: a fixed salt and a random hash
const ok = timingSafeEqual(hash(password, a.salt), a.hash);
return ok && users.has(name);                      // 113 ms, and 111 ms for a real account
```

* **Do the slow work in both cases**, with the same cost settings. When the settings are raised, the
  stand-in must follow. An account whose hash still has the old cost is told apart until its next sign-in:
  29 ms against 117.
* **Count failed attempts for a name that does not exist as well**, or the lock-out tells.
* **Find the other early returns**: an empty password, a disabled account, an account that signs in
  elsewhere.
* **Answer a reset the same for everybody**: "if there is an account, we have sent a mail". Send the mail
  after the answer, from a queue.
* **Cover sign-up, invitations and the second-factor page.** Sign-up can say it in a mail to the address.
* **Order the checks**: whether the caller may ask at all comes first, or 403 and 404 tell the two apart.
* **Limit attempts by address and by account.** This hides a difference, and only a limit stops the patient.

Failure-mode check: **can I tell the two cases apart with a stopwatch?**

The error text is `[R:an-error-answer-hides-the-cause]`. The comparison is
`[R:a-secret-is-compared-in-constant-time]`.
