+++
tag = "R:standing-privilege-is-elevation-that-expires"
title = "Administrative access is elevated just in time, for a stated reason, and expires; standing admin is reserved for monitored break-glass accounts"
error_class = "Leaving administrators permanently in privileged roles because elevation is inconvenient -- so every phished session, stolen token or compromised laptop belonging to an administrator is an administrative compromise, privileged actions are indistinguishable from routine ones, and the break-glass account is either missing when it is needed or unmonitored when it is used"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "NIST SP 800-207, Zero Trust Architecture; NIST SP 800-53 Rev. 5, AC-6 Least Privilege; Microsoft Entra, Privileged Identity Management and emergency access account guidance"
status = { kind = "partial", by = "type:E0308 + lint:standing-grant-to-a-person + pack-detector:grants-check:standing-privilege-is-elevation-that-expires", uncovered = "a grant to a group whose members are permanent, and rights on servers", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. Privilege that is always on is always available to whoever holds the session, and an administrator's session is the target every intrusion works towards; just-in-time elevation shrinks that window from always to the hour it is being used."
+++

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
