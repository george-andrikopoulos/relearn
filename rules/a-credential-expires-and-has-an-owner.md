+++
tag = "R:a-credential-expires-and-has-an-owner"
title = "Every credential that cannot be federated expires, has a named owner, and can be revoked without an outage"
error_class = "Issuing a static credential -- an API key, a personal access token, a client secret, a signing key, a database password -- with no expiry, no recorded owner and no rehearsed rotation, so it outlives the person and the purpose it was made for, nobody knows what breaks if it is revoked, and therefore nobody revokes it when it leaks"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "NIST SP 800-57 Part 1, Recommendation for Key Management (cryptoperiods); OWASP Secrets Management Cheat Sheet; extended from commits vaultwarden f1ff613; casdoor dc906f06; kratos e6af6db3; supabase auth cf74a14; cal.com 613e9f078, read 2026-12-23"
status = { kind = "partial", by = "type:E0061 + lint:secret-without-end + pack-detector:grants-check:a-credential-expires-and-has-an-owner", uncovered = "a key that no export lists, and a rotation that nobody has tried", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. A credential that has never been rotated is one whose rotation has never been tested, and the first attempt then happens during an incident, under pressure, against a dependency map nobody wrote down -- which is why leaked keys stay valid for days after they are found."
+++

Federation (`R:a-workload-holds-no-stored-key`) removes most stored secrets. What remains is a
liability with three required attributes, and a credential missing any one of them is unmanaged.

* **An expiry, set at issue.** Choose the shortest lifetime the rotation procedure can sustain.
  An organisation policy that caps lifetimes beats a calendar reminder.
* **An owner** -- a team or a person who answers for it -- recorded beside the secret in the
  secret manager's metadata, not in a wiki.
* **A rehearsed rotation.** Two valid credentials overlap during rollover: issue the new one,
  deploy it, verify, revoke the old. Rotation is then routine, and revoking during an incident is
  not the first time anyone has tried it.

Keep it in a secret manager the workload reads at run time -- never in a repository, an image
layer, or a CI variable a debug step can print -- and scan for it anyway: a leaked-credential gate
on push, with push protection where the host offers it.

Tokens issued to people follow the same shape: access tokens short (minutes), refresh tokens
rotated on use and revocable server-side, and sessions ended on logout and on any password or
authenticator change.

* **End everything that the old password had opened**: other sessions, refresh tokens, "remember this
  device" for the second factor, and reset links that are still in a mailbox. The same holds when the email
  address changes. Vaultwarden, Casdoor, Kratos, Supabase Auth and Cal.com had each left one alive.
* **A new reset link ends the older ones.**

Failure-mode check: **if this credential leaked an hour ago, who would be paged, and how long until
it stops working?**
