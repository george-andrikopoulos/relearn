---
name: domain-iam
description: "Engineering discipline for working in iam. Covers: a credential expires and has an owner; a federated trust pins the subject; a grant ends when its reason ends; a grant is derived from use; a one time code is spent in one step; a passkey is two factors only with uv; a principal is one human or one workload; a token is verified not decoded; a webauthn ceremony is verified server side; a workload holds no stored key; an iam change is reviewed as code; an oauth client uses pkce and exact redirects; authorization is per object and fails closed; phishing resistant means origin bound; recovery is the weakest authenticator; standing privilege is elevation that expires"
---

# domain: iam rules

## Every credential that cannot be federated expires, has a named owner, and can be revoked without an outage [R:a-credential-expires-and-has-an-owner]

> Written down from NIST SP 800-57 Part 1, Recommendation for Key Management (cryptoperiods); OWASP Secrets Management Cheat Sheet.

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

Failure-mode check: **if this credential leaked an hour ago, who would be paged, and how long until
it stops working?**

## A federated trust names exactly which workload may assume it, by issuer, audience and subject [R:a-federated-trust-pins-the-subject]

> Written down from GitHub Docs, Security hardening with OpenID Connect (the sub claim, its customisation, and the repository_id and repository_owner_id claims); AWS IAM User Guide, creating a role for OIDC federation; Google Cloud, Workload Identity Federation with deployment pipelines (attribute conditions).

Federation replaces "who holds the key" with "who satisfies the condition". A token from a shared
issuer -- GitHub's `token.actions.githubusercontent.com`, GitLab's, a public cluster's -- is genuine
for every tenant of that issuer, so the condition is the only thing that tells your job from
anyone else's.

```json
"Condition": {
  "StringEquals": {
    "token.actions.githubusercontent.com:aud": "sts.amazonaws.com",
    "token.actions.githubusercontent.com:sub": "repo:acme/payments:environment:production"
  }
}
```

* **Issuer, audience and subject -- all three.** The audience stops a token minted for another
  service being replayed here; the subject says which workload. A condition on `aud` alone admits
  the whole provider.
* **Pin the subject exactly.** `repo:acme/*` admits every repository in the organisation, and
  `repo:acme/payments:*` admits every branch and every `pull_request` run. Prefer a protected
  **environment** in the subject, so the role is reachable only after that environment's required
  reviewers and branch rules have passed.
* **Pin immutable identifiers where the provider offers them.** A repository or organisation
  *name* can be freed and registered again by someone else; GitHub's `repository_id` and
  `repository_owner_id` claims cannot. Put them in a customised `sub` template, or add them as
  conditions.
* **On Google Cloud, set an attribute condition on the provider** -- map `assertion.repository_id`
  and restrict on it -- and bind the role to that attribute's principal set, never to the whole
  pool.
* **One role per deploy target**, so a pinned subject buys a small blast radius
  (`R:a-grant-is-derived-from-use`).

The trust anchor must sit where the workload cannot write it
(`R:anchor-outside-the-checked-partys-reach`): a job that can edit its own role's trust policy has
granted itself whatever that role can reach.

Failure-mode check: **which other repository, branch or pull request on this issuer could mint a
token that satisfies this condition?**

## Every grant is tied to the reason it exists, and is removed automatically when that reason ends [R:a-grant-ends-when-its-reason-ends]

> Written down from NIST SP 800-53 Rev. 5, AC-2 Account Management (including disabling inactive accounts); RFC 7643 and RFC 7644, System for Cross-domain Identity Management (SCIM).

Access that has no recorded reason has no condition for removal, so it is never removed.

* **Grant through groups that mirror the reason** -- team, role, project -- driven from the HR
  system or identity source of truth, so a move or a departure changes group membership and access
  follows. A direct individual grant is an exception, with an expiry.
* **Provision with SCIM** to every application that supports it, so disabling a person in the
  identity provider disables them everywhere. List the applications that cannot, and deprovision
  those by a checked procedure on the day.
* **Temporary grants carry their expiry from creation**
  (`R:standing-privilege-is-elevation-that-expires`).
* **Disable on inactivity**: a person's account unused for a set period, a service identity with no
  authentication in its last-used data, a key never used. Disable first; delete after a grace
  period.
* **Access reviews show usage.** Present last-used dates and the grant's reason, and default unused
  grants to removal.
* **The leaver checklist covers what the identity provider cannot see**: personal access tokens and
  SSH keys on code hosts, service keys they issued, shared secrets they knew
  (`R:a-credential-expires-and-has-an-owner`).

Failure-mode check: **if this person changed teams today, which of their grants would still be there
in a month, and why?**

## A permission set is derived from what the principal actually does, never granted by wildcard or by a broad built-in role [R:a-grant-is-derived-from-use]

> Written down from AWS IAM User Guide, Security best practices in IAM, and IAM Access Analyzer policy generation; Google Cloud, IAM role recommendations and the guidance against basic roles; Microsoft Azure RBAC best practices.

Least privilege is a measured set, not an aspiration. A grant is the list of actions, on the list
of resources, that this principal has a reason to touch -- written down, scoped, and reviewable.

* **No wildcards in production policy.** `"Action": "*"`, `"Resource": "*"`, `s3:*` on every
  bucket: each is a decision not made. Where an API genuinely needs a resource wildcard (some list
  calls), scope the action and add conditions.
* **No basic roles.** Google Cloud's Owner, Editor and Viewer, and broad built-ins such as
  `AdministratorAccess` or subscription-wide `Contributor`, carry thousands of permissions. Use a
  predefined service role or a custom one.
* **Derive from use.** Run the workload under a candidate policy outside production, then generate
  or trim the policy from what it actually called: IAM Access Analyzer's policy generation from
  CloudTrail, Google Cloud's role recommender, last-accessed data. Repeat on a schedule; unused
  permissions are found, not remembered.
* **Scope by resource and condition**: a named bucket, a resource tag, a source network,
  `aws:PrincipalOrgID`. A permission with no resource scope covers everything of that type,
  including what is created next year.
* **Put guardrails above the grant.** Service control policies, organisation policies and
  permission boundaries cap what any grant inside them can reach, so one over-broad grant is not a
  full escape.
* **Lint policies in the gate** (`R:an-iam-change-is-reviewed-as-code`): a wildcard fails before it
  ships.

Failure-mode check: **if this principal's credentials were stolen now, what could the thief do that
its job never does?**

## Spend a one-time code in the same step that accepts it [R:a-one-time-code-is-spent-in-one-step]

> Written down from Commits keycloak 11c147887a (CVE-2026-118030), 641c549949; dex da93fee; gitea f3bdcc58a, a5a323ccc; authelia 5d3e7a018 -- read 2026-12-23.

A one-time password, an authorization code, a device code, a reset link and an invitation are all good for
one use. The proof of that use is a write, and only one request may win it.

```sql
-- wrong: SELECT the code, check it, then mark it used. Two requests pass the check.
DELETE FROM codes WHERE code_hash = ? AND expires_at > ? RETURNING user_id;
-- no row: refuse. It was used, it is too old, or it never existed.
```

* **Let one conditional write decide**: a `DELETE ... RETURNING`, an `UPDATE ... WHERE used_at IS NULL`,
  or a compare-and-swap of the counter. Count the rows, and refuse on zero.
* **Issue the session after that write**, never before it or beside it.
* **Record the last accepted step of a time-based code.** It stays valid for its whole window, usually 30
  seconds and often more, so without a record it can be used again.
* **Bring the code to one form before both checks.** In gitea a space around a used code made it look new.
* **Treat a second use as a signal.** For a refresh token, end the whole family (RFC 9700 4.14.2), and
  allow a short grace period for a client that asked twice.
* **Store a hash of the code**, with an expiry that is checked in the same statement.
* **Test it with two requests at once.** Exactly one may succeed.

Failure-mode check: **if this request arrived twice in the same millisecond, which line refuses the
second?**

The database half is `[R:a-write-checks-how-many-rows-it-changed]`. Codes in OAuth also need
`[R:an-oauth-client-uses-pkce-and-exact-redirects]`.

## A passkey counts as multi-factor only when the server requires and checks the user-verified flag [R:a-passkey-is-two-factors-only-with-uv]

> Written down from W3C Web Authentication Level 3 (user presence and user verification, the authenticator data flags, UserVerificationRequirement); NIST SP 800-63B-4 (multi-factor cryptographic authenticators).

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

## Every principal is exactly one human or one workload; nothing is shared, and neither borrows the other's credentials [R:a-principal-is-one-human-or-one-workload]

> Written down from NIST SP 800-53 Rev. 5, AC-2 Account Management, IA-2 Identification and Authentication (Organizational Users) and IA-9 Service Identification and Authentication; CIS Controls v8, Control 5 Account Management.

The audit log, the deprovisioning process and the blast radius all assume that a principal is one
thing. A shared identity breaks all three together.

* **People sign in as themselves**, through the identity provider, with their own MFA. A shared
  `admin` login, a team mailbox used as an account, a cloud root user used day to day: replace each
  with individual accounts and a group that grants the role.
* **Workloads run as workloads.** A pipeline using an engineer's token stops working the day they
  leave -- or, worse, keeps working. Give it its own federated identity
  (`R:a-workload-holds-no-stored-key`).
* **People do not become service accounts.** Where a person must act with a workload's
  permissions, use audited impersonation or role assumption that keeps their own identity in the
  session (AWS `sts:SourceIdentity`, Google Cloud service-account impersonation, logged with the
  caller) instead of downloading the service account's key.
* **One workload, one identity.** Two services sharing a role share each other's permissions and
  each other's compromise; the union of two jobs is neither job's least privilege
  (`R:a-grant-is-derived-from-use`).
* **The cloud root and global-admin accounts are break-glass only**
  (`R:standing-privilege-is-elevation-that-expires`).

Failure-mode check: **for the last privileged action in this log, can I name the one person or the
one deployment that took it?**

## A bearer token is verified -- signature under a pinned algorithm, issuer, audience and time -- before any claim in it is read [R:a-token-is-verified-not-decoded]

> Written down from RFC 7519, JSON Web Token; RFC 8725, JSON Web Token Best Current Practices; RFC 7517, JSON Web Key; extended from commits keycloak 068526593d, read 2026-12-23.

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

## A WebAuthn ceremony is verified on the server against a challenge it issued, the expected origin and RP ID, the flags it requires, and the credential it stored [R:a-webauthn-ceremony-is-verified-server-side]

> Written down from W3C Web Authentication Level 3, Registering a New Credential and Verifying an Authentication Assertion (the relying-party operations); FIDO Alliance, Client to Authenticator Protocol (CTAP) 2.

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

## A workload authenticates by the identity its platform attests, never by a key copied into it [R:a-workload-holds-no-stored-key]

> Written down from Google Cloud, Workload Identity Federation and Best practices for managing service account keys; AWS IAM User Guide, OIDC federation and EKS Pod Identity; Microsoft Entra Workload ID, workload identity federation; the SPIFFE specification.

A workload's identity is something its platform can prove, not something you hand it. Every
mainstream runtime issues the workload a signed, short-lived statement of who it is, and the cloud
exchanges that statement for a short-lived credential. Use that path, and keep no key to steal.

| Runs on | Attested identity | Exchanged at |
|---|---|---|
| GitHub Actions, GitLab CI, other CI | the job's OIDC ID token (`permissions: id-token: write`) | AWS `AssumeRoleWithWebIdentity`, Google Cloud Workload Identity Federation, an Entra federated credential |
| Kubernetes | a projected service-account token | EKS Pod Identity or IRSA, Workload Identity Federation for GKE, AKS Workload Identity |
| A cloud VM or function | the instance metadata service | the attached role or service account -- nothing to store |
| On-premises or across clouds | an X.509 or JWT SVID from SPIFFE/SPIRE, or a machine certificate | the cloud's federation endpoint, or AWS IAM Roles Anywhere |

* **Let the SDK's default credential chain find it.** Code that reads a key from an environment
  variable and passes it to the client by hand is code that will be given a key.
* **Forbid key creation where the platform allows it**: the Google Cloud organisation policy
  `iam.disableServiceAccountKeyCreation`, a service control policy denying `iam:CreateAccessKey`
  outside a named exception. The exception list is the inventory of what still holds a secret.
* **What genuinely cannot federate** -- a third-party API that issues only static keys -- is
  governed by `R:a-credential-expires-and-has-an-owner`, not waved through by this rule.
* **The trust condition is now the secret.** Federation moves the attack from stealing a key to
  satisfying a trust policy; `R:a-federated-trust-pins-the-subject` is the other half of this rule,
  and neither is safe without the other.

When a leaked key is found, report where it is and how long it is, never the key
(`R:report-the-hit-not-the-match`), and revoke it before anything else: rewriting the commit does
not un-leak it.

Failure-mode check: **if this workload's whole configuration were published tomorrow, what in it
would still authenticate?**

## An IAM change -- a role, a policy, a trust, a grant -- is made in version-controlled code, reviewed for what it grants, linted, and reconciled against what is live [R:an-iam-change-is-reviewed-as-code]

> Written down from AWS IAM Access Analyzer, policy validation and custom policy checks; Google Cloud, Policy Intelligence and organisation policy constraints; the Open Policy Agent and Cedar policy languages.

IAM configuration is the most security-sensitive code in the estate, and the code most often
changed by hand.

* **Declare it** -- Terraform or OpenTofu, CloudFormation, Pulumi, Crossplane -- and apply it only
  from a pipeline whose own identity is federated and narrowly trusted
  (`R:a-federated-trust-pins-the-subject`). People read; the pipeline writes.
* **Review it for what it grants, not for what it says** (`R:review-against-contract-not-plan`).
  The reviewer needs the effective-permissions change, not only the text diff: a role described as
  read-only whose policy includes `iam:PassRole` can write.
* **Lint it in the gate**: wildcard actions and resources, `iam:PassRole` or `sts:AssumeRole` on
  `*`, a public `"Principal": "*"`, a federated trust with no subject condition, known escalation
  paths. IAM Access Analyzer's policy checks, Checkov, Trivy and Conftest policies all run against
  a plan before it applies.
* **Reconcile live against declared.** Run drift detection on a schedule, and alert on IAM changes
  made outside the pipeline -- the audit-log events for `PutRolePolicy`, `AttachRolePolicy`,
  `UpdateAssumeRolePolicy`, `SetIamPolicy`. A change that bypassed review is an incident until
  explained.
* **The pipeline that applies IAM cannot widen its own trust**
  (`R:anchor-outside-the-checked-partys-reach`): its role is managed from a separate, more
  restricted stack.

Failure-mode check: **for the last permission granted in this account, can I find the pull request,
the reviewer and the reason?**

## An OAuth client uses the authorization code flow with PKCE, exact redirect-URI matching and state and nonce, never the implicit or password grants [R:an-oauth-client-uses-pkce-and-exact-redirects]

> Written down from RFC 9700, Best Current Practice for OAuth 2.0 Security; RFC 7636, Proof Key for Code Exchange; OpenID Connect Core 1.0; RFC 9449, OAuth 2.0 Demonstrating Proof of Possession (DPoP).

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

## Authorization is decided per request, per object, in one place, and anything it cannot answer is a deny [R:authorization-is-per-object-and-fails-closed]

> Written down from OWASP API Security Top 10 (2023), API1 Broken Object Level Authorization and API5 Broken Function Level Authorization; OWASP Authorization Cheat Sheet; extended from commits keycloak f2326fc9f4, 6619484c65, f115df863f; authentik 5a185bbb5; gitea a5a323ccc; authelia b8985b57b, b6d1d60ba, read 2026-12-23.

Knowing who the caller is answers nothing about what they may do. Every request that reaches a
resource asks a second question -- may *this* principal perform *this* action on *this* object --
and the default answer is no.

* **Per object, not per route.** `GET /invoices/{id}` behind a sign-in is a read of every invoice
  by every user until the handler checks that invoice's owner or tenant against the caller. Load the
  object and authorize against its attributes, or filter the query by the caller's tenant so other
  rows are never fetched.
* **One decision point.** Route every check through one authorization function or policy engine
  (OPA, Cedar, a library such as Casbin), invoked by the framework's middleware, so "this route
  forgot" is a missing annotation a test can find rather than a missing `if` nobody can.
* **Every door runs the same check.** A second way in (a device flow, an API token, basic auth, a
  package registry) must refuse a disabled account, an expired token and a missing PKCE as the first one
  does. Keycloak, authentik and gitea had each left one open.
* **Bring a name to one form before you compare it**, in the login, the ban list and the access rule.
  Authelia missed a ban when the user name was written in other letters.
* **Fail closed.** No matching rule, an engine error, a timeout, an unknown role, an unparseable
  claim: each one is a deny. Model the outcome as `Allow | Deny(reason)`, matched exhaustively --
  never a boolean that an exception path leaves `true`
  (`R:make-illegal-states-unrepresentable`).
* **The caller's identity comes from the verified token** (`R:a-token-is-verified-not-decoded`),
  never from a request field. A `user_id` or `tenant_id` in the body is an input to check, not a
  principal.
* **Test the negative.** For each endpoint, a test that a user in another tenant gets a refusal. A
  suite of happy paths cannot see this class at all.

Failure-mode check: **if I change the ID in this request to one I do not own, which line says no?**

## Phishing-resistant MFA is FIDO2/WebAuthn or PKI bound to the origin; a code the user can type or a prompt they can approve is not [R:phishing-resistant-means-origin-bound]

> Written down from NIST SP 800-63B-4, Digital Identity Guidelines: Authentication and Authenticator Management (phishing resistance, AAL2 and AAL3, syncable authenticators); CISA, Implementing Phishing-Resistant MFA (fact sheet, 2022); OMB M-22-09; W3C Web Authentication Level 3.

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

## Account recovery is an authenticator, and an account is only as strong as its weakest enrolled method or recovery path [R:recovery-is-the-weakest-authenticator]

> Written down from NIST SP 800-63B-4 (multiple authenticators and account recovery); CISA, Implementing Phishing-Resistant MFA (fact sheet, 2022).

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

## Administrative access is elevated just in time, for a stated reason, and expires; standing admin is reserved for monitored break-glass accounts [R:standing-privilege-is-elevation-that-expires]

> Written down from NIST SP 800-207, Zero Trust Architecture; NIST SP 800-53 Rev. 5, AC-6 Least Privilege; Microsoft Entra, Privileged Identity Management and emergency access account guidance.

Privilege that is always on is always available to whoever holds the session. Make it something
you ask for.

* **Eligible, not active.** Engineers are *eligible* for an admin role and activate it for a bounded
  time -- an hour, a shift -- with a reason, a ticket reference, and phishing-resistant
  re-authentication at activation (`R:phishing-resistant-means-origin-bound`). Roles that can
  change production add an approver. Entra Privileged Identity Management, Google Cloud's
  Privileged Access Manager, a temporary-elevation workflow over AWS IAM Identity Center, or a vault
  issuing short-lived credentials all provide this.
* **Expiry is automatic.** Removal does not depend on anyone remembering; the grant ends at its
  deadline.
* **Elevation is an event.** Alert on activation, and log who, why, and what was done during it.
* **Break-glass accounts**: two of them, not dependent on the federated identity provider that may
  be what is down, protected by FIDO2 keys held in separate places, excluded from conditional-access
  rules that could lock them out, alerting on every sign-in, and exercised on a schedule. An
  emergency account nobody has signed into since it was created is a hypothesis, not a control.

Failure-mode check: **if an administrator's laptop were compromised right now, what could the
attacker do without triggering an approval or an alert?**

<!-- relearn:generated v0.1.0 sha256=c7ed7e5eabb42e2f20d535b94e225d093b1aebef181a8b1d5bbe9d4663118828 rules=R:a-credential-expires-and-has-an-owner,R:a-federated-trust-pins-the-subject,R:a-grant-ends-when-its-reason-ends,R:a-grant-is-derived-from-use,R:a-one-time-code-is-spent-in-one-step,R:a-passkey-is-two-factors-only-with-uv,R:a-principal-is-one-human-or-one-workload,R:a-token-is-verified-not-decoded,R:a-webauthn-ceremony-is-verified-server-side,R:a-workload-holds-no-stored-key,R:an-iam-change-is-reviewed-as-code,R:an-oauth-client-uses-pkce-and-exact-redirects,R:authorization-is-per-object-and-fails-closed,R:phishing-resistant-means-origin-bound,R:recovery-is-the-weakest-authenticator,R:standing-privilege-is-elevation-that-expires -- DO NOT EDIT; regenerate with `relearn build` -->
