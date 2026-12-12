+++
tag = "R:a-token-is-verified-not-decoded"
title = "A bearer token is verified -- signature under a pinned algorithm, issuer, audience and time -- before any claim in it is read"
error_class = "Reading claims from a JWT or other bearer token after decoding it but before, or instead of, verifying it: accepting whatever algorithm its header names (including `none`, or an HMAC keyed with the issuer's public key), skipping the issuer or audience check, ignoring `exp` and `nbf`, or fetching the verification key from a location the token itself supplies -- so any party able to produce a well-formed token chooses its own identity"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "RFC 7519, JSON Web Token; RFC 8725, JSON Web Token Best Current Practices; RFC 7517, JSON Web Key"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. Every JWT library offers a decode that does not verify, because debugging needs one, and it returns the same claims object the verifying call does. Code that reads a claim cannot tell which of the two produced it."
+++

Base64 is not a signature. Every claim in a token is attacker-controlled text until the signature
has been checked against a key you chose, and the token's context against what you expected.

Verify with a maintained library's verifying entry point -- never its `decode` -- and configure
all of this:

1. **The algorithm comes from your configuration, never from the header.** Allow-list exactly the
   algorithms the issuer uses (`RS256`, `ES256`, `EdDSA`). `alg: none` and the
   RSA-public-key-as-HMAC-secret confusion both work only where the header chooses.
2. **The key comes from the issuer you configured**: its discovery document's `jwks_uri`, selected
   by `kid`, cached and refreshed on rotation. Never from a `jku`, `x5u` or embedded `jwk` header
   in the token being checked (`R:anchor-outside-the-checked-partys-reach`).
3. **`iss` equals the expected issuer exactly, and `aud` contains this service.** A token minted
   for another API of the same issuer is genuine, and must still be refused here.
4. **`exp` and `nbf` are checked**, with a small explicit clock-skew allowance -- seconds, not
   hours.
5. **The token type is checked** where the issuer sets `typ` (RFC 8725's explicit typing), so an
   ID token is never accepted as an access token.

Then parse the claims into a domain type once (`R:parse-dont-validate`): a handler receives a
`VerifiedPrincipal`, never a raw token, so "forgot to verify on this route" is not expressible.

A JWT cannot be revoked before it expires. Keep access-token lifetimes short and put revocation
where it can work (`R:a-credential-expires-and-has-an-owner`).

Failure-mode check: **if I hand this endpoint a token I signed myself, carrying the claims I want,
which line refuses it?**
