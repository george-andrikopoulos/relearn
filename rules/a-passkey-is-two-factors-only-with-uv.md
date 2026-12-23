+++
tag = "R:a-passkey-is-two-factors-only-with-uv"
title = "A passkey counts as multi-factor only when the server requires and checks the user-verified flag"
error_class = "Replacing a password with a passkey, or counting a security key as the whole of a strong sign-in, while requesting user verification as preferred or discouraged and never checking the UV flag in authenticatorData -- so a stolen or unattended authenticator signs with a touch, the sign-in is single-factor, and the account is recorded as MFA-protected"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "W3C Web Authentication Level 3 (user presence and user verification, the authenticator data flags, UserVerificationRequirement); NIST SP 800-63B-4 (multi-factor cryptographic authenticators)"
status = { kind = "partial", by = "type:E0308 + lint:user-verification-not-required + pack-test:blackbox:a-passkey-is-two-factors-only-with-uv", uncovered = "an option that is left out, and the registration of a key", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. The WebAuthn option defaults to preferred, which lets an authenticator with no PIN or biometric sign anyway, and a relying party that reads only the request it sent, rather than the flags it got back, cannot tell a two-factor sign-in from a one-factor one."
+++

WebAuthn reports two different facts. **User presence** (`UP`, flag bit 0) means someone touched
the authenticator. **User verification** (`UV`, bit 2) means the authenticator itself checked a PIN
or a biometric. A passkey with `UV` is something you have *and* something you know or are; without
it, it is only something you have.

* **Passwordless sign-in requests `userVerification: "required"` and then checks that `UV` is set
  in the response.** The request option is advice to the client; `"preferred"`, the default, lets
  an authenticator with no PIN sign anyway. Only the flag inside the signed `authenticatorData` is
  evidence.
* **As a second factor after a password, `UP` alone is acceptable** -- the password is the other
  factor. Record which case applied, so an audit can tell a two-factor sign-in from a one-factor
  one.
* **Record the assurance on the session**: which credential, whether `UV` was verified, and when.
  A step-up for a sensitive action -- changing the recovery address, adding an authenticator, a
  large transfer -- re-runs the ceremony with `UV` required instead of trusting the sign-in's.
* **Do not infer it from the authenticator type.** A platform authenticator usually verifies; a
  security key with no PIN or fingerprint enrolled cannot. Check the flag, every time.

Failure-mode check: **if someone picked this authenticator up off a desk, what would they still
need in order to sign in?**
