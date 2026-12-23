+++
tag = "R:recovery-is-the-weakest-authenticator"
title = "Account recovery is an authenticator, and an account is only as strong as its weakest enrolled method or recovery path"
error_class = "Enforcing FIDO2 or another strong factor at sign-in while leaving a weaker path into the same account -- an emailed or SMS reset link, security questions, a help-desk reset on caller-supplied details, a fallback to TOTP, or a single enrolled key with nothing behind it -- so an attacker takes the recovery path, or a lost key locks the user out and the support process that rescues them becomes the attack"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "NIST SP 800-63B-4 (multiple authenticators and account recovery); CISA, Implementing Phishing-Resistant MFA (fact sheet, 2022)"
status = { kind = "partial", by = "type:E0423 + pack-test:blackbox:recovery-is-the-weakest-authenticator", uncovered = "the help desk", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. Social-engineered help-desk resets are a recurring initial-access path into organisations that had already enforced strong MFA: the attacker does not defeat the factor, they ask someone to replace it."
+++

An account's strength is the minimum over every way in. A phishing-resistant sign-in with an SMS
reset is an SMS-protected account with extra steps.

* **Enrol at least two authenticators before a strong factor is enforced** -- two security keys,
  or a key and a platform passkey -- so a loss is an inconvenience, not a recovery event. Ask for
  the second at enrolment, when the user is already there.
* **Recovery binds to something of equal strength**: another enrolled FIDO2 credential, recovery
  codes generated at enrolment and stored hashed, or identity re-proofing in person or against a
  verified credential. Not an email link, not SMS, not knowledge questions.
* **A help-desk reset is a ceremony, not a conversation.** It requires verification a caller cannot
  obtain by research -- a live check against an identity document, an approval from the person's
  manager through a separately authenticated channel -- and it notifies the account on every
  channel it has.
* **Every recovery and authenticator change is an event**: notify the user out of band, log it, and
  treat a recovery followed at once by a new authenticator enrolment as high risk.
* **Remove what was replaced.** Enrolling FIDO2 and leaving TOTP enabled keeps the TOTP path open
  (`R:phishing-resistant-means-origin-bound`).

Failure-mode check: **if I wanted this account and could not phish its key, which path would I try
next?**
