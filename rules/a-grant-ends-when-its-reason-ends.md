+++
tag = "R:a-grant-ends-when-its-reason-ends"
title = "Every grant is tied to the reason it exists, and is removed automatically when that reason ends"
error_class = "Granting access for a project, an incident, a role or an employment and never removing it -- movers keep their old team's access, leavers keep accounts in systems outside the central identity provider, temporary grants become permanent, and service identities outlive the service -- so access accumulates, reviews re-approve what nobody remembers, and dormant accounts become the quietest way in"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "NIST SP 800-53 Rev. 5, AC-2 Account Management (including disabling inactive accounts); RFC 7643 and RFC 7644, System for Cross-domain Identity Management (SCIM)"
status = { kind = "partial", by = "pack-detector:grants-check:a-grant-ends-when-its-reason-ends", uncovered = "an account in a system that the export does not cover", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. A grant with no recorded reason has no condition for its own removal, so it is removed only by a review -- and a reviewer shown a list of grants with no usage and no reason approves the list."
+++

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
