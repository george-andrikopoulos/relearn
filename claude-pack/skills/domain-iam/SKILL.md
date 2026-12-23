---
name: domain-iam
description: "Engineering discipline for working in iam. Covers: a credential expires and has an owner; a disabled account loses its sessions and tokens; a federated trust pins the subject; a forks code never runs with your secrets; a grant ends when its reason ends; a grant is derived from use; a one time code is spent in one step; a passkey is two factors only with uv; a principal is one human or one workload; a secret is compared in constant time; a sign in starts a new session; a token is verified not decoded; a webauthn ceremony is verified server side; a workload holds no stored key; an answer does not say who has an account; an email address is not an identity; an iam change is reviewed as code; an ldap bind needs a password; an oauth client uses pkce and exact redirects; authorization is per object and fails closed; phishing resistant means origin bound; recovery is the weakest authenticator; standing privilege is elevation that expires; text in an ldap filter is escaped"
---

# domain: iam rules

## Every credential that cannot be federated expires, has a named owner, and can be revoked without an outage [R:a-credential-expires-and-has-an-owner]

> Partly held by type:E0061 + lint:secret-without-end + pack-detector:grants-check:a-credential-expires-and-has-an-owner where the controls pack is installed; a key that no export lists, and a rotation that nobody has tried is held by this instruction alone, and without the pack so is the whole rule.

> Written down from NIST SP 800-57 Part 1, Recommendation for Key Management (cryptoperiods); OWASP Secrets Management Cheat Sheet; extended from commits vaultwarden f1ff613; casdoor dc906f06; kratos e6af6db3; supabase auth cf74a14; cal.com 613e9f078, read 2026-12-23.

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

## Disabling an account or changing its password ends every session and token it has [R:a-disabled-account-loses-its-sessions-and-tokens]

> Partly held by pack-test:blackbox:a-disabled-account-loses-its-sessions-and-tokens where the controls pack is installed; a kind of credential that the test does not name, and a token checked without the database is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits argo-cd 20ed703e0; authentik 7329df298, 5ebcd8342; zitadel 1494f91f8; grafana a3a7916597; gitea 688d4a1f7, c43eb7c33; vaultwarden 448e6ac, f1ff613; mastodon 844870273, 5fb1c3e93; better-auth 67743ed6e; immich 382481735 -- read 2026-12-23.

Sign-in checks the account. Every later request checks the session, and the session was made before the
change.

```sql
SELECT a.id FROM session s JOIN account a ON a.id = s.account_id
WHERE s.token = ?1 AND NOT a.disabled AND s.created_at >= a.valid_from;
```

With three sessions, one of a disabled account and one from before a password change, the plain lookup by
token found all three. This one found the third only.

* **Check the account at each use, not only at sign-in.** With the query above one update ends everything. A
  list of sessions to delete misses the one created meanwhile.
* **Set `valid_from` to now** when the password, the second factor or the e-mail address changes, and when
  the user asks to sign out everywhere.
* **Mind the clock's step.** With times in whole seconds, a session made in the same second as the change
  passed the query. A counter on the account, copied into each session and compared with `=`, has no such gap.
* **Test the session's own end too.** The query above leaves it out.
* **Count every credential the account can hold**: sessions, refresh tokens, OAuth grants, API keys, SSH
  keys, "remember this device" tokens. Two projects ended the sessions and forgot one of the others.
* **A token that is checked without the database lives until it expires.** Keep it to minutes, and check the
  account when it is refreshed.
* **Put it in the one function that changes the account.** One project did it in a single API method, and
  the other ways to delete the user did not.
* **A sign-in must not enable the account again.** One project's sign-in undid an administrator's decision.
* **After a password change, keep the current session only by giving it a new identifier.**

Failure-mode check: **an hour after I disable this account, which of its credentials still works?**

When to disable is `[R:a-grant-ends-when-its-reason-ends]`. The new identifier is
`[R:a-sign-in-starts-a-new-session]`.

## A federated trust names exactly which workload may assume it, by issuer, audience and subject [R:a-federated-trust-pins-the-subject]

> Partly held by lint:federated-trust-without-subject-json + lint:federated-trust-without-subject-hcl where the controls pack is installed; a trust made in a console, and a name that was freed and taken by somebody else is held by this instruction alone, and without the pack so is the whole rule.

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

## Code from a fork runs without your secrets and without a token that can write [R:a-forks-code-never-runs-with-your-secrets]

> Partly held by lint:fork-code-with-secrets + lint:zizmor:dangerous-triggers where the controls pack is installed; a fork's code fetched in a `run:` step, its artifact, and a line with an ignore comment is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits dgraph 4543aab; boa c9aaad1; cue 61bcbc9; materialize deb8d58a; langchain 1a95252f0; grafana cd5c383c0a; prisma e58b9dacd; checkout f9e715a -- read 2026-12-23.

On GitHub, `pull_request` from a fork gets no secrets and a token that only reads. `pull_request_target` and
`workflow_run` get both, because they are meant to run your code and not theirs.

```yaml
on: pull_request_target
steps:
  - uses: actions/checkout@<commit>
    with: { ref: "${{ github.event.pull_request.head.sha }}" }   # their code
  - run: npm ci && npm test                                      # with your token
```

* **Use `pull_request` for everything that builds, tests or lints.** One project had chosen the other for
  its lint job.
* **Split a job that needs both.** The first half runs on `pull_request` and only stores the number of the
  request. The second, on `workflow_run`, has the token and never touches the fork's files.
* **Treat what the first half stored as input.** A request can change the first half itself, and a number
  that is a number may name another request. Find the request from the run's own commit, and read its labels
  and state from the API.
* **Give a machine of your own to no fork**, under either trigger. What one run leaves there, the next finds.
* **Building is running.** An install script, a test, a build file or a linter's configuration is code.
* **A job on `pull_request_target` that checks nothing out is fine**: one that sets a label needs the right
  to write and no files. Give it that permission only.
* **Forbid the trigger with a check** that has a short list of exceptions. Prisma has such a check.

Failure-mode check: **which workflow of mine runs a file that a stranger can change, and what is in its
environment?**

The token's size is `[R:a-grant-is-derived-from-use]`. A title spliced into `run:` is
`[R:never-build-a-command-from-text]`.

## Every grant is tied to the reason it exists, and is removed automatically when that reason ends [R:a-grant-ends-when-its-reason-ends]

> Partly held by pack-detector:grants-check:a-grant-ends-when-its-reason-ends where the controls pack is installed; an account in a system that the export does not cover is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by lint:aws-grant-of-everything-json + lint:aws-grant-of-everything-hcl + lint:aws-grant-of-everything-yaml where the controls pack is installed; a long list of named actions that nobody uses, and `"Resource": "*"` is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0382 + type:TS2673 + pack-test:blackbox:a-one-time-code-is-spent-in-one-step where the controls pack is installed; a store behind the type that reads first and deletes afterwards is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits keycloak 11c147887a (CVE-2026-118030), 641c549949; dex da93fee; gitea f3bdcc58a, a5a323ccc; authelia 5d3e7a018 -- read 2026-12-23; extended from commits supabase auth bdbf01e; node-oidc-provider 9fec9d67, 5f95881a; better-auth 54c1b693c, read 2026-12-23.

A one-time password, an authorization code, a device code, a reset link and an invitation are all good for
one use. The proof of that use is a write, and only one request may win it.

```sql
-- wrong: SELECT the code, check it, then mark it used. Two requests pass the check.
DELETE FROM codes WHERE code_hash = ? AND expires_at > ? RETURNING user_id;
-- no row: refuse. It was used, it is too old, or it never existed.
```

* **Let one conditional write decide**: a `DELETE ... RETURNING`, an `UPDATE ... WHERE used_at IS NULL`,
  or a compare-and-swap of the counter. Count the rows, and refuse on zero.
* **Choose `UPDATE` where a second use must be recognised.** After a `DELETE` a used code and an invented
  one look the same. Keep the row until it expires, and the second use can end what the first one gave.
* **Issue the session after that write**, never before it or beside it.
* **Record the last accepted step of a time-based code.** It stays valid for its whole window, usually 30
  seconds and often more, so without a record it can be used again. Keep a record of used proofs as long as
  the proof is accepted, clock allowance included. node-oidc-provider and better-auth kept it too short.
* **Bring the code to one form before both checks.** In gitea a space around a used code made it look new.
* **Treat a second use as a signal.** For a refresh token, end the whole family (RFC 9700 4.14.2). A grace
  period for a client that asked twice is not in that RFC, and a thief can use it too, so keep it to seconds.
* **Limit the wrong tries.** Six digits are a million values: count the failures for each account (RFC 4226
  7.3), and store such a code under a keyed hash, since a plain one is searched at once.
* **Spend a mailed link on a POST.** Programs that scan mail open links. Show a page with a button.
* **Store a hash of the code**, with an expiry that is checked in the same statement.
* **Test it with many requests at once.** Exactly one may succeed. In SQLite, eight threads with one code:
  read-then-write accepted it more than once in 200 rounds of 200, and each single statement above never.

Failure-mode check: **if this request arrived twice in the same millisecond, which line refuses the
second?**

The database half is `[R:a-write-checks-how-many-rows-it-changed]`. Codes in OAuth also need
`[R:an-oauth-client-uses-pkce-and-exact-redirects]`.

## A passkey counts as multi-factor only when the server requires and checks the user-verified flag [R:a-passkey-is-two-factors-only-with-uv]

> Partly held by type:E0308 + lint:user-verification-not-required + pack-test:blackbox:a-passkey-is-two-factors-only-with-uv where the controls pack is installed; an option that is left out, and the registration of a key is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0308 + pack-detector:grants-check:a-principal-is-one-human-or-one-workload where the controls pack is installed; a password that several people share, which every record shows as one user is held by this instruction alone, and without the pack so is the whole rule.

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

## Compare a secret with a function that takes the same time for every wrong answer [R:a-secret-is-compared-in-constant-time]

> Partly held by type:E0369 + type:TS2367 + lint:secret-compared-py + lint:secret-compared-php where the controls pack is installed; a secret kept as plain text under a name that does not say so, and a search in a set of secrets is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits casdoor 5b3bc2b9; better-auth ed7b6c9ac; authelia c310049fa; authentik b32f33b6f, 28a07c7eb; oauth2-proxy ad57a93; mattermost 414fadb35; grafana 053868f593; jose 96b2d47; keycloak ecb3abbf3f; hono 91def7ca; node-oidc-provider 7d964caa -- read 2026-12-23.

`==` stops at the first character that differs. A caller who can ask many times can learn from the time.

```js
import { createHmac, randomBytes, timingSafeEqual } from "node:crypto";
const KEY = randomBytes(32);
const mac = (s) => createHmac("sha256", KEY).update(s).digest();
const same = (given, expected) => timingSafeEqual(mac(given), mac(expected));
```

* **Use the library's function**: `timingSafeEqual` in Node, `hmac.compare_digest` in Python,
  `subtle.ConstantTimeCompare` in Go, `MessageDigest.isEqual` in Java, the `subtle` crate in Rust.
* **In Python, pass bytes.** `hmac.compare_digest` raises `TypeError` for a `str` that is not ASCII, so a
  strange token becomes a 500.
* **Hash both sides first.** Node's function throws when the lengths differ, and an error for a wrong
  length is an answer of its own. Go's returns at once.
* **Do not pad to an equal length by hand.** With a buffer sized by `string.length`, "éa" was equal to "éb".
  Count bytes, or let the hash do it.
* **Better, never compare.** Store the hash of a token and look it up by that hash. For a MAC or a password,
  call the library's `verify`.
* **Give an unknown user the same work.** If a missing account skips the password hash, the time says who is
  registered. Hash against a fixed dummy.
* **Give a secret a type without equality.** In Rust, a `Secret` with no `PartialEq` makes `a == b` a compile
  error (E0369), and one method `matches` does the right thing.

Failure-mode check: **for each `==` with a secret on one side: who may call it, and how often?**

Storing only the hash is also in `[R:a-one-time-code-is-spent-in-one-step]`.

## A sign-in starts a new session, with a new identifier [R:a-sign-in-starts-a-new-session]

> Partly held by type:E0382 + pack-test:blackbox:a-sign-in-starts-a-new-session where the controls pack is installed; a new password or a higher right in the middle of a session is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits passport 7e9b9cf, a77271f; gitea bcc13f388; grafana 1e5778174c; authelia 3816aa4df, bf517e6bd -- read 2026-12-23.

The identifier in the cookie is the key to the session. If it was there before the sign-in, someone else
may know it: from a shared computer, a sister site that can set cookies, or a link.

```js
app.post("/login", async (req, res, next) => {
  const user = await verify(req.body);
  if (!user) return res.sendStatus(401);
  req.session.regenerate((err) => {            // a new identifier; the old one is dead
    if (err) return next(err);
    req.session.userId = user.id;
    res.redirect(303, "/");
  });
});
```

Without `regenerate`, the cookie planted before the sign-in answered as the user. With it, as nobody.

* **Make a new identifier at every rise in rights**: the password, the second factor, the switch to an
  administrator. Authelia did it for the first factor and later for the second.
* **Delete the old session in the store.** A new cookie alone leaves the old key working.
* **Carry over by name what must survive**, such as a basket. Copying the whole object copies what an
  attacker put there.
* **Accept only identifiers that you made.** An unknown one gets a new session, not one under that name.
* **End the session at sign-out in the store too**, not only in the browser.
* **Name the cookie with `__Host-`**, and set `Secure`, `Path=/`, `HttpOnly` and `SameSite`. No sister site can
  then set it. With a `Domain`, or another path, the browser refuses the cookie.
* **Test it**: take a cookie, sign in with it, and use the old value again. It must be nobody.

Failure-mode check: **if I knew this browser's cookie an hour before the sign-in, what can I do now?**

What else ends a session is `[R:a-credential-expires-and-has-an-owner]`.

## A bearer token is verified -- signature under a pinned algorithm, issuer, audience and time -- before any claim in it is read [R:a-token-is-verified-not-decoded]

> Partly held by type:E0599 + lint:token-decoded-js + pack-test:blackbox:a-token-is-verified-not-decoded where the controls pack is installed; claims read with base64 by hand, and a wrong issuer or key in the configuration is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by lint:webauthn-by-hand + pack-test:blackbox:a-webauthn-ceremony-is-verified-server-side where the controls pack is installed; the registration of a key: its attestation, its CBOR and its counter is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by lint:stored-cloud-key-in-workflow + lint:long-lived-key-made + lint:zizmor:use-trusted-publishing where the controls pack is installed; a key under another name, in an `.npmrc`, on a server or in a container is held by this instruction alone, and without the pack so is the whole rule.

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

## Answer the same, in the same time, whether or not the account exists [R:an-answer-does-not-say-who-has-an-account]

> Partly held by pack-test:blackbox:an-answer-does-not-say-who-has-an-account where the controls pack is installed; a page that the test does not name, and a difference too small for a stopwatch is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits keycloak 72baa368c1, a46b9453ec; authelia e95c6a294, 9a8c6602d; better-auth caf9ceeea; vaultwarden 88bea44; gitea 2cb5ec598; discourse 5b9da3ab3b -- read 2026-12-23.

The words "wrong user name or password" are the same for both. The time is not: a password hash is slow on
purpose, and it is skipped when there is nobody to check.

```js
const account = users.get(name);
if (!account) return false;                        // 0.02 ms, and 105 ms for a real account

const a = users.get(name) ?? nobody;               // nobody: a fixed salt and a random hash
const ok = timingSafeEqual(hash(password, a.salt), a.hash);
return ok && users.has(name);                      // 113 ms, and 111 ms for a real account
```

* **Do the slow work in both cases**, with the same cost settings. When the settings are raised, the
  stand-in must follow. An account whose hash still has the old cost is told apart until its next sign-in:
  29 ms against 117.
* **Count failed attempts for a name that does not exist as well**, or the lock-out tells.
* **Find the other early returns**: an empty password, a disabled account, an account that signs in
  elsewhere.
* **Answer a reset the same for everybody**: "if there is an account, we have sent a mail". Send the mail
  after the answer, from a queue.
* **Cover sign-up, invitations and the second-factor page.** Sign-up can say it in a mail to the address.
* **Order the checks**: whether the caller may ask at all comes first, or 403 and 404 tell the two apart.
* **Limit attempts by address and by account.** This hides a difference, and only a limit stops the patient.

Failure-mode check: **can I tell the two cases apart with a stopwatch?**

The error text is `[R:an-error-answer-hides-the-cause]`. The comparison is
`[R:a-secret-is-compared-in-constant-time]`.

## Know a user by issuer and subject, never by an email address [R:an-email-address-is-not-an-identity]

> Partly held by type:E0599 + type:TS2345 + pack-test:blackbox:an-email-address-is-not-an-identity where the controls pack is installed; an invitation or a reset that finds the account by its address is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits casdoor 7c6e5206, 1a406376, d929e6a2; cal.com 9ae238175; zitadel 2ad5cf14, dbbab754; supabase auth deb6d9e; vaultwarden 8835ccb; kratos 8e29b68a; grafana b1fc0861f1; better-auth da7e50bee; OpenID Connect Core 5.7 and 8.1 -- read 2026-12-23.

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
  A provider may also make a different `sub` for each site, from the host of its redirect address (OpenID
  Connect Core 8.1). Ask before you move to another domain.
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

## An IAM change -- a role, a policy, a trust, a grant -- is made in version-controlled code, reviewed for what it grants, linted, and reconciled against what is live [R:an-iam-change-is-reviewed-as-code]

> Partly held by pack-detector:trail-check + pack-detector:owners-check + lint:grant-made-by-hand where the controls pack is installed; what a reviewer approves, and drift that is older than the audit log that is read is held by this instruction alone, and without the pack so is the whole rule.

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

## Refuse an empty password before an LDAP bind [R:an-ldap-bind-needs-a-password]

> Partly held by type:E0308 + pack-test:blackbox:an-ldap-bind-needs-a-password where the controls pack is installed; another place in the program that binds is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits dex 6e3e174; vault 0699b2150; gitea f0a989c1d -- read 2026-12-23; RFC 4513 5.1.2.

A bind with a name and no password is a legal request for an anonymous connection. Some servers grant it,
and the answer is "success".

```text
ldapwhoami -x -D uid=ann,dc=x -w wrong    ldap_bind: Invalid credentials (49)
ldapwhoami -x -D uid=ann,dc=x -w ""       anonymous      exit 0
```

The second line is the right user name, no password, and a success.

* **Refuse the empty password in the program, before the bind.** Then the server's settings do not matter.
* **Do not rely on the server.** OpenLDAP refuses this by default, and allowed it above with `allow
  bind_anon_dn`. You do not control the directory that a customer connects.
* **Check the text that will be sent**, after any trimming.
* **Refuse a failed search as well.** No entry, or more than one, is not a user.
* **Test it**: sign in as a real user with an empty password.

Failure-mode check: **which line refuses the empty password, and does it run before the bind?**

The search before the bind is `[R:text-in-an-ldap-filter-is-escaped]`.

## An OAuth client uses the authorization code flow with PKCE, exact redirect-URI matching and state and nonce, never the implicit or password grants [R:an-oauth-client-uses-pkce-and-exact-redirects]

> Partly held by type:E0451 + lint:oauth-weak-flow + pack-test:blackbox:an-oauth-client-uses-pkce-and-exact-redirects where the controls pack is installed; the addresses registered at the provider, and a `nonce` that nobody compares is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0616 + type:TS2339 + pack-test:blackbox:authorization-is-per-object-and-fails-closed where the controls pack is installed; a policy that is wrong, and a route or list that the test does not name is held by this instruction alone, and without the pack so is the whole rule.

> Written down from OWASP API Security Top 10 (2023), API1 Broken Object Level Authorization and API5 Broken Function Level Authorization; OWASP Authorization Cheat Sheet; extended from commits keycloak f2326fc9f4, 6619484c65, f115df863f; authentik 5a185bbb5; gitea a5a323ccc; authelia b8985b57b, b6d1d60ba, read 2026-12-23; extended from commits supabase auth b6878c2; next-auth d008b9b7, read 2026-12-23.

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
* **A token outlives a ban.** Look at the account's state as well as the signature, on each request or at
  least at each refresh. Supabase Auth had answered banned users for as long as their token lived.
* **An error object is not a user.** NextAuth returned one where a session was expected, and a check for
  "something is there" let it pass.
* **The caller's identity comes from the verified token** (`R:a-token-is-verified-not-decoded`),
  never from a request field. A `user_id` or `tenant_id` in the body is an input to check, not a
  principal.
* **Test the negative.** For each endpoint, a test that a user in another tenant gets a refusal. A
  suite of happy paths cannot see this class at all.

Failure-mode check: **if I change the ID in this request to one I do not own, which line says no?**

## Phishing-resistant MFA is FIDO2/WebAuthn or PKI bound to the origin; a code the user can type or a prompt they can approve is not [R:phishing-resistant-means-origin-bound]

> Partly held by type:E0004 + type:E0423 where the controls pack is installed; what the provider or a report calls phishing-resistant is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0423 + pack-test:blackbox:recovery-is-the-weakest-authenticator where the controls pack is installed; the help desk is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0308 + lint:standing-grant-to-a-person + pack-detector:grants-check:standing-privilege-is-elevation-that-expires where the controls pack is installed; a grant to a group whose members are permanent, and rights on servers is held by this instruction alone, and without the pack so is the whole rule.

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

## Escape a value for the place in LDAP where it goes: a filter, a name, or neither [R:text-in-an-ldap-filter-is-escaped]

> Partly held by type:E0423 + lint:ldap-filter-from-text-go + pack-test:blackbox:text-in-an-ldap-filter-is-escaped + lint:ldap-filter-from-text-py where the controls pack is installed; a filter whose text comes from the configuration is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits gitea 6efbe4943; keycloak c8009b4627; authentik a1076d784; dex 3705207, for the password; metabase 51bb58265c and vault eadbe9650, for a name -- read 2026-12-23; RFC 4514 2.4; RFC 4515 3.

A filter is a small language. The user name is data inside it, as in SQL, but there are no parameters.

```text
(uid=*)               finds ann and bob
(uid=\2a)             finds nobody: it means a user whose name is an asterisk
(cn=Ann (Ops))        Bad search filter (-7)
(cn=Ann \28Ops\29)    finds ann
```

* **In a filter, use the library's filter escape**: `ldap.EscapeFilter` in Go, `escape_filter_chars` in
  python-ldap. It writes `*`, `(`, `)`, `\` and the zero byte as `\2a`, `\28`, `\29`, `\5c` and `\00`.
* **In a distinguished name, use the other one.** There the special characters are `,`, `+`, `"`, `\`, `<`,
  `>` and `;`, the zero byte, a space or `#` at the beginning, and a space at the end. One project used these
  in a filter, and `*` passed.
* **Escape the password for neither.** It is a field of the bind request. Escaping it locked out the users
  with a special character in theirs.
* **Escape values that come from the directory too.** A group's name can contain brackets.
* **Then require exactly one entry**, and bind as that entry's own name.

Failure-mode check: **what does this search find for a user named `*`?**

The rule for SQL is `[R:a-value-is-bound-never-spliced]`.

<!-- relearn:generated v0.8.1 sha256=a14ff84c18f66002c2ed8cb60e0b27389b50c8daa29590e49ed2fea2d7a1a832 rules=R:a-credential-expires-and-has-an-owner,R:a-disabled-account-loses-its-sessions-and-tokens,R:a-federated-trust-pins-the-subject,R:a-forks-code-never-runs-with-your-secrets,R:a-grant-ends-when-its-reason-ends,R:a-grant-is-derived-from-use,R:a-one-time-code-is-spent-in-one-step,R:a-passkey-is-two-factors-only-with-uv,R:a-principal-is-one-human-or-one-workload,R:a-secret-is-compared-in-constant-time,R:a-sign-in-starts-a-new-session,R:a-token-is-verified-not-decoded,R:a-webauthn-ceremony-is-verified-server-side,R:a-workload-holds-no-stored-key,R:an-answer-does-not-say-who-has-an-account,R:an-email-address-is-not-an-identity,R:an-iam-change-is-reviewed-as-code,R:an-ldap-bind-needs-a-password,R:an-oauth-client-uses-pkce-and-exact-redirects,R:authorization-is-per-object-and-fails-closed,R:phishing-resistant-means-origin-bound,R:recovery-is-the-weakest-authenticator,R:standing-privilege-is-elevation-that-expires,R:text-in-an-ldap-filter-is-escaped -- DO NOT EDIT; regenerate with `relearn build` -->
