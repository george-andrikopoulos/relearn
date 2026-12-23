+++
tag = "R:a-principal-is-one-human-or-one-workload"
title = "Every principal is exactly one human or one workload; nothing is shared, and neither borrows the other's credentials"
error_class = "Sharing one account among several people, running a workload under a person's credentials (a developer's personal access token in CI, an administrator's key on a server), letting people sign in as a service account, or reusing one service identity across unrelated workloads -- so an action in the audit log cannot be attributed, a leaver's access cannot be removed without breaking production, and one compromise spans every user of the shared identity"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "NIST SP 800-53 Rev. 5, AC-2 Account Management, IA-2 Identification and Authentication (Organizational Users) and IA-9 Service Identification and Authentication; CIS Controls v8, Control 5 Account Management"
status = { kind = "partial", by = "type:E0308 + pack-detector:grants-check:a-principal-is-one-human-or-one-workload", uncovered = "a password that several people share, which every record shows as one user", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. The audit log, deprovisioning and blast radius all assume a principal is one thing; a shared identity breaks all three at once, and the breakage surfaces only when someone leaves or something is compromised."
+++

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
