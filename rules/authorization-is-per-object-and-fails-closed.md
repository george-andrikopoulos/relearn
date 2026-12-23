+++
tag = "R:authorization-is-per-object-and-fails-closed"
title = "Authorization is decided per request, per object, in one place, and anything it cannot answer is a deny"
error_class = "Treating authentication as authorization -- checking that a caller is signed in but not that this caller may act on this object -- or scattering ad hoc checks through handlers so one route forgets, or letting an error, a missing policy or an unmatched rule fall through to allow -- so changing an ID in a URL reads another customer's record, and a timeout in the policy engine grants access"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "OWASP API Security Top 10 (2023), API1 Broken Object Level Authorization and API5 Broken Function Level Authorization; OWASP Authorization Cheat Sheet; extended from commits keycloak f2326fc9f4, 6619484c65, f115df863f; authentik 5a185bbb5; gitea a5a323ccc; authelia b8985b57b, b6d1d60ba, read 2026-12-23; extended from commits supabase auth b6878c2; next-auth d008b9b7, read 2026-12-23"
status = { kind = "partial", by = "type:E0616 + type:TS2339 + pack-test:blackbox:authorization-is-per-object-and-fails-closed", uncovered = "a policy that is wrong, and a route or list that the test does not name", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. Broken object-level authorization heads the OWASP API list because it is invisible to the happy path: every test signs in as the owner of the object it fetches, so the missing check never fails a test."
+++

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
