+++
tag = "R:a-workload-holds-no-stored-key"
title = "A workload authenticates by the identity its platform attests, never by a key copied into it"
error_class = "Giving a CI job, container, VM or function a long-lived credential -- a cloud access key pair, a service-account JSON key, a client secret, a personal access token -- in an environment variable, a secret store or a file, when the platform it runs on can attest its identity and exchange that for a short-lived token, so a credential that never expires sits wherever the workload's configuration has been copied, logged or cached, and its theft is indistinguishable from its use"
home = { kind = "domain", name = "iam" }
created = "2026-12-12"
origin = "codified"
source = "Google Cloud, Workload Identity Federation and Best practices for managing service account keys; AWS IAM User Guide, OIDC federation and EKS Pod Identity; Microsoft Entra Workload ID, workload identity federation; the SPIFFE specification"
status = { kind = "partial", by = "lint:stored-cloud-key-in-workflow + lint:long-lived-key-made + lint:zizmor:use-trusted-publishing", uncovered = "a key under another name, in an `.npmrc`, on a server or in a container", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the IAM set. A stored key is the commonest way a cloud credential leaks -- committed, printed in a build log, baked into an image layer -- and every major platform now offers the alternative: the runtime vouches for the workload, and the workload trades that attestation for a token that expires in minutes."
+++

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
