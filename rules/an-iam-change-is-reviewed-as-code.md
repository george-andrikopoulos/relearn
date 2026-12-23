+++
tag = "R:an-iam-change-is-reviewed-as-code"
title = "An IAM change -- a role, a policy, a trust, a grant -- is made in version-controlled code, reviewed for what it grants, linted, and reconciled against what is live"
error_class = "Changing roles, policies, trust relationships or group memberships by hand in a console or CLI, so the change has no reviewer, no diff, no record of why, and no check for wildcards, public principals or escalation paths, and the live configuration drifts from anything written down -- until an incident asks who granted what and nothing can answer"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "AWS IAM Access Analyzer, policy validation and custom policy checks; Google Cloud, Policy Intelligence and organisation policy constraints; the Open Policy Agent and Cedar policy languages"
status = { kind = "partial", by = "pack-detector:trail-check + pack-detector:owners-check + lint:grant-made-by-hand", uncovered = "what a reviewer approves, and drift that is older than the audit log that is read", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. IAM configuration is the most security-sensitive configuration in a cloud estate and the most often changed by hand, because a console makes a grant one click and a pull request makes it ten minutes."
+++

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
