+++
tag = "R:a-grant-is-derived-from-use"
title = "A permission set is derived from what the principal actually does, never granted by wildcard or by a broad built-in role"
error_class = "Granting a principal `*` actions or resources, a basic or broad built-in role (Owner, Editor, AdministratorAccess, Contributor at subscription scope) or a policy copied from an example, because the exact permissions were never worked out -- so every principal can do far more than its job, a compromise of any one is a compromise of everything it can reach, and nobody can say what removing a permission would break"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "AWS IAM User Guide, Security best practices in IAM, and IAM Access Analyzer policy generation; Google Cloud, IAM role recommendations and the guidance against basic roles; Microsoft Azure RBAC best practices"
status = { kind = "partial", by = "lint:aws-grant-of-everything-json + lint:aws-grant-of-everything-hcl + lint:aws-grant-of-everything-yaml", uncovered = "a long list of named actions that nobody uses, and `\"Resource\": \"*\"`", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. A wildcard grant is what gets written when the real permission list is not known, and once it works nothing ever forces the list to be found -- so the cost lands on the day the principal is compromised, as everything it could reach."
+++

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
