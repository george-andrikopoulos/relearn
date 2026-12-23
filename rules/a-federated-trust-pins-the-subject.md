+++
tag = "R:a-federated-trust-pins-the-subject"
title = "A federated trust names exactly which workload may assume it, by issuer, audience and subject"
error_class = "Writing the trust policy of a federated role or identity provider so that it checks the token's issuer or audience but not its subject, or matches the subject with a wildcard or a mutable name -- so any repository on the CI provider, any branch, any pull-request run, or a repository re-registered under a freed name can assume a role meant for one deployment job"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "GitHub Docs, Security hardening with OpenID Connect (the sub claim, its customisation, and the repository_id and repository_owner_id claims); AWS IAM User Guide, creating a role for OIDC federation; Google Cloud, Workload Identity Federation with deployment pipelines (attribute conditions)"
status = { kind = "partial", by = "lint:federated-trust-without-subject-json + lint:federated-trust-without-subject-hcl", uncovered = "a trust made in a console, and a name that was freed and taken by somebody else", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. A CI provider's OIDC issuer is shared by every customer it has. A trust policy that accepts the issuer and the audience accepts every repository on that provider: the token is genuine, signed, unexpired, and from a stranger. The misconfiguration has been found in published scans of real cloud accounts."
+++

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
