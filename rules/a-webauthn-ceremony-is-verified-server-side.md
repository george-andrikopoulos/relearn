+++
tag = "R:a-webauthn-ceremony-is-verified-server-side"
title = "A WebAuthn ceremony is verified on the server against a challenge it issued, the expected origin and RP ID, the flags it requires, and the credential it stored"
error_class = "Implementing WebAuthn registration or sign-in by trusting the browser -- accepting a client-chosen or reused challenge, skipping the origin or RP ID hash check, not checking the user-present and user-verified flags, not verifying the signature over authenticatorData and the client-data hash, not binding the credential ID to the account it was registered to, or hand-parsing CBOR -- so the cryptographic guarantee FIDO2 was chosen for is never actually checked"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "W3C Web Authentication Level 3, Registering a New Credential and Verifying an Authentication Assertion (the relying-party operations); FIDO Alliance, Client to Authenticator Protocol (CTAP) 2"
status = { kind = "partial", by = "lint:webauthn-by-hand + pack-test:blackbox:a-webauthn-ceremony-is-verified-server-side", uncovered = "the registration of a key: its attestation, its CBOR and its counter", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. The browser API is the visible half of WebAuthn and the easy half; a relying party can call it, receive a credential, and store it without ever performing the verification steps the specification lists for the server -- and every sign-in will appear to work."
+++

FIDO2's guarantee is a signature that the server verifies. Everything the browser does is input
to that verification, and a relying party that skips a step has WebAuthn's user experience without
its security. Use a maintained server library that implements the specification's relying-party
steps -- `webauthn-rs`, Yubico's `java-webauthn-server`, `py_webauthn`, `@simplewebauthn/server`,
`go-webauthn` -- and configure it. Do not parse CBOR or COSE keys by hand.

What the server checks, and the library must be configured to check:

* **The challenge**: at least 16 bytes from a CSPRNG, generated server-side, bound to this session
  and this ceremony, used once, expiring in minutes. A challenge the client chose proves nothing; a
  reused one is a replay.
* **`clientDataJSON`**: `type` is `webauthn.create` or `webauthn.get` as appropriate, `challenge`
  equals the one issued, and `origin` is in an explicit allow-list of your origins -- exact match,
  never a suffix.
* **`rpIdHash`** in `authenticatorData` equals the SHA-256 of your RP ID.
* **Flags**: `UP` is set, and `UV` is set whenever policy requires user verification
  (`R:a-passkey-is-two-factors-only-with-uv`).
* **The signature**, over `authenticatorData || SHA-256(clientDataJSON)`, with the public key stored
  at registration for *this* credential ID -- and that credential belongs to the account being
  signed into. On a usernameless (discoverable-credential) sign-in, the account is the one the
  `userHandle` and the stored credential name, never a username the client also sent.
* **`signCount`**: if the stored and received counts are both non-zero and the received one is not
  greater, flag a possibly cloned authenticator. Synced passkeys commonly report 0 every time; that
  is not an error.
* **At registration**: store the credential ID, public key, sign count, transports, AAGUID and the
  `BE`/`BS` flags, and refuse a credential ID already registered to another account. Verify
  attestation only where a policy uses it (`R:phishing-resistant-means-origin-bound`); `none` is
  the right default for a consumer site.

Model the ceremony's states as types (`R:typestate-for-protocols`): an issued challenge that
verification consumes can be neither reused nor skipped.

Failure-mode check: **if an attacker replays yesterday's assertion, or one signed for another
origin, which check refuses it?**
