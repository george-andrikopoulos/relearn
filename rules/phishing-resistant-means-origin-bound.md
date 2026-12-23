+++
tag = "R:phishing-resistant-means-origin-bound"
title = "Phishing-resistant MFA is FIDO2/WebAuthn or PKI bound to the origin; a code the user can type or a prompt they can approve is not"
error_class = "Treating any second factor as phishing-resistant -- SMS or voice codes, TOTP apps, push notifications with or without number matching, email links -- when each produces something a real-time phishing proxy can relay to the real site, so an account described as protected by MFA is taken over through a lookalike domain that forwards the password and the code together"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "NIST SP 800-63B-4, Digital Identity Guidelines: Authentication and Authenticator Management (phishing resistance, AAL2 and AAL3, syncable authenticators); CISA, Implementing Phishing-Resistant MFA (fact sheet, 2022); OMB M-22-09; W3C Web Authentication Level 3"
status = { kind = "partial", by = "type:E0004 + type:E0423", uncovered = "what the provider or a report calls phishing-resistant", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. Adversary-in-the-middle phishing kits that proxy the real login page are commodity tooling; they defeat every factor whose output a person can be persuaded to hand over, and organisations that had enforced MFA have been compromised through exactly that gap."
+++

A factor resists phishing when the secret it proves cannot be presented to the wrong site, even by
a user who has been fooled. FIDO2/WebAuthn does this mechanically: the browser puts the page's
origin into what the authenticator signs, and each credential is scoped to one relying-party ID,
so a credential for `bank.example` never signs for `bank-example.login.top`. The user's judgement
is not part of the check.

| Factor | Phishing-resistant |
|---|---|
| FIDO2 security key; platform passkey (Windows Hello, Touch ID, Android) | yes -- origin-bound by the browser |
| Smart card, PIV or certificate-based authentication bound to the TLS channel | yes |
| Push approval, with or without number matching | no -- the user approves the attacker's session |
| TOTP app, SMS, voice call, emailed code or link | no -- relayable in real time |

* **Privileged accounts use FIDO2 and nothing else.** Administrators, identity-provider admins,
  cloud-console and CI/CD owners, break-glass accounts: enforce it with the identity provider's
  authentication-strength or conditional-access policy, not by asking.
* **Offer a phishing-resistant option to everyone.** NIST SP 800-63B-4 requires an AAL2 verifier
  to offer one.
* **Synced or device-bound is a decision, recorded.** A synced passkey's private key lives in a
  platform account and can be restored onto a new device. NIST allows syncable authenticators at
  AAL2 and requires a non-exportable key at AAL3. Where AAL3 is the target, require device-bound
  credentials -- by attestation, or by refusing a credential whose backup-eligible (`BE`) flag is
  set -- and accept that a lost key is then a recovery event
  (`R:recovery-is-the-weakest-authenticator`).
* **Remove the weaker factor; do not add FIDO2 beside it.** A sign-in page that still accepts SMS
  is phished through the SMS path. An account is as strong as its weakest enrolled method.

Failure-mode check: **if the user typed their password into a perfect copy of this sign-in page,
what would the attacker still be missing?**
