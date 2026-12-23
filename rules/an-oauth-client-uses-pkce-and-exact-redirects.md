+++
tag = "R:an-oauth-client-uses-pkce-and-exact-redirects"
title = "An OAuth client uses the authorization code flow with PKCE, exact redirect-URI matching and state and nonce, never the implicit or password grants"
error_class = "Building OAuth 2.0 or OpenID Connect sign-in on the implicit grant, the resource-owner password grant, or an authorization code flow without PKCE; registering wildcard or prefix-matched redirect URIs; omitting state or nonce -- so authorization codes and tokens are intercepted, redirected to an attacker's URL or injected into a victim's session, or the client collects people's passwords itself and bypasses the identity provider's MFA"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "RFC 9700, Best Current Practice for OAuth 2.0 Security; RFC 7636, Proof Key for Code Exchange; OpenID Connect Core 1.0; RFC 9449, OAuth 2.0 Demonstrating Proof of Possession (DPoP)"
status = { kind = "partial", by = "type:E0451 + lint:oauth-weak-flow + pack-test:blackbox:an-oauth-client-uses-pkce-and-exact-redirects", uncovered = "the addresses registered at the provider, and a `nonce` that nobody compares", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. The OAuth security best current practice retired the implicit and password grants and made PKCE universal, but tutorials, older SDK samples and generated code still show the retired flows, and each of them works on the first try."
+++

The OAuth 2.0 Security Best Current Practice (RFC 9700) retired the shortcuts most tutorials still
show.

* **Authorization code with PKCE, for every client**, public and confidential alike:
  `code_challenge_method=S256` and a fresh high-entropy `code_verifier` per request. PKCE stops a
  stolen or injected authorization code being redeemed by anyone but the client that started the
  flow.
* **No implicit grant** (`response_type=token`): it puts access tokens in the URL fragment, the
  browser history and referrer headers. **No resource-owner password grant**: a client that
  collects passwords defeats the identity provider's MFA, FIDO2 included
  (`R:phishing-resistant-means-origin-bound`).
* **Exact redirect-URI matching.** Register full URIs and compare by exact string. A wildcard
  subdomain or a prefix match lets an open redirect, or any page on the domain, receive the code.
* **`state` binds the response to the session that started it, and OpenID Connect's `nonce` binds
  the ID token to it.** Generate both per request and verify both on return.
* **The ID token is for the client; the access token is for the API.** The client verifies the ID
  token (`R:a-token-is-verified-not-decoded`) to learn who signed in. It never sends an ID token to
  an API as authorization, and an API never accepts one.
* **Keep tokens out of page script's reach where possible** -- a backend-for-frontend holding them
  server-side behind an HttpOnly session cookie -- and rotate refresh tokens on use or
  sender-constrain them (DPoP, mutual TLS).
* **Use a certified OpenID Connect library** rather than assembling URLs and parsing responses by
  hand.

Failure-mode check: **if an attacker obtained the authorization code from a log or a redirect, what
stops them redeeming it?**
