+++
tag = "R:an-email-address-is-not-an-identity"
title = "Know a user by issuer and subject, never by an email address"
error_class = "Finding or linking an account by the email address that an identity provider reports, so that whoever can claim that address there takes over the account here"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits casdoor 7c6e5206, 1a406376, d929e6a2; cal.com 9ae238175; zitadel 2ad5cf14, dbbab754; supabase auth deb6d9e; vaultwarden 8835ccb, 1c89e17; kratos 8e29b68a; grafana b1fc0861f1 -- read 2026-12-23"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had fixed it. Read only; no takeover was run."
+++

An email address is a way to reach someone. It changes, it is given to another person later, and some
providers report one that nobody has checked.

```sql
CREATE TABLE identities (
  issuer  TEXT NOT NULL,
  subject TEXT NOT NULL,
  user_id INTEGER NOT NULL REFERENCES users(id),
  PRIMARY KEY (issuer, subject)
);
```

* **Find the user by `iss` and `sub` together.** One provider's `sub` means nothing at another.
* **Do not link by a matching address.** Let the user sign in the old way first, with the second factor if
  the account has one, and add the new identity from there.
* **If you must link by address, ask two things**: is `email_verified` true, and may this provider speak
  for this domain? A company's own provider may, for its own domain only.
* **Refuse when the answer is missing.** An absent `email_verified` is not a yes.
* **Compare the `sub` of the userinfo answer with the `sub` of the ID token**, and drop the answer if they
  differ. Vaultwarden's library could do it, and was not told what to expect.
* **Search inside one tenant.** Zitadel linked across organisations.
* **When an address changes, it is unverified again**, and the reset links sent to the old one stop working.
* **An address that is taken but unverified** proves nothing about who took it. Whoever registers it first
  must not keep their password when the owner arrives.

Failure-mode check: **if I register my victim's address at a provider that never checks it, whose account
do I open?**

One account for each person is `[R:a-principal-is-one-human-or-one-workload]`. The token itself is
`[R:a-token-is-verified-not-decoded]`.
