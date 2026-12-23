+++
tag = "R:a-token-is-verified-not-decoded"
title = "A bearer token is verified -- signature under a pinned algorithm, issuer, audience and time -- before any claim in it is read"
error_class = "Reading claims from a bearer token that was decoded but not fully verified, so any party able to produce a well-formed token chooses its own identity"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "RFC 7519, JSON Web Token; RFC 8725, JSON Web Token Best Current Practices; RFC 7517, JSON Web Key; extended from commits keycloak 068526593d, read 2026-12-23"
status = { kind = "partial", by = "type:E0599 + lint:token-decoded-js + pack-test:blackbox:a-token-is-verified-not-decoded", uncovered = "claims read with base64 by hand, and a wrong issuer or key in the configuration", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. Every JWT library offers a decode that does not verify, because debugging needs one, and it returns the same claims object the verifying call does. Code that reads a claim cannot tell which of the two produced it."
+++

Base64 is not a signature. Every claim in a token is attacker-controlled text until the signature has
been checked against a key you chose, and the token's context against what you expected.

* **Call a maintained library's verifying entry point, never its `decode`**, and configure all of
  what follows.
* **Take the algorithm from your configuration, never from the header.** Allow-list exactly the
  algorithms the issuer uses (`RS256`, `ES256`, `EdDSA`). `alg: none` and the
  RSA-public-key-as-HMAC-secret confusion both work only where the header chooses.
* **Take the key from the issuer you configured**: its discovery document's `jwks_uri`, selected by
  `kid`, cached and refreshed on rotation. Never take it from a `jku`, `x5u` or embedded `jwk` header in
  the token being checked.
* **Require `iss` to equal the expected issuer exactly, and `aud` to contain this service.** A token
  minted for another API of the same issuer is genuine, and must still be refused here.
* **Check `exp` and `nbf`**, with a small explicit clock-skew allowance: seconds, not hours.
* **Use the bytes you verified.** If the signature is checked over the raw text and the message is then
  read by another parser, a repeated or encoded name can give the second one a message nobody signed
  (keycloak 068526593d). Read the claims from the verifier's own result, and refuse duplicates.
* **Check the token type** where the issuer sets `typ` (RFC 8725's explicit typing), so an ID token is
  never accepted as an access token.
* **Parse the verified claims into a domain type once.** A handler receives a `VerifiedPrincipal`,
  never a raw token, so "forgot to verify on this route" is not expressible.
* **Keep access-token lifetimes short, and put revocation where it can work.** A JWT cannot be revoked
  before it expires.

Failure-mode check: **if I hand this endpoint a token I signed myself, carrying the claims I want,
which line refuses it?**

The key's source is a case of `[R:anchor-outside-the-checked-partys-reach]`; the domain type, of
`[R:parse-dont-validate]`; the lifetime, of `[R:a-credential-expires-and-has-an-owner]`.
