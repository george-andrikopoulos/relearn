+++
tag = "R:rattle-is-a-research-preview"
title = "Rattle is an unmaintained research preview: pin its commit, record why it was chosen, and keep it out of production"
error_class = "Choosing Rattle for a deployed service, or to vet untrusted code, because it is formally verified -- when its own README says that it is not audited, not maintained and has known holes in both the language and the proof checker -- or depending on a moving branch or an unofficial fork, so a proof that passed last month cannot be reproduced"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), README.md, rattle/README.md, rattle/docs/GUIDE.md (What is missing) and rattle/docs/THREAT_MODEL.md -- read 2026-12-21"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The word verified does the persuading, and the warning box at the top of the README says the opposite about use. Unofficial ports, a continuation fork and rattle-named crates were already public on the day this was written, so the name no longer identifies one toolchain."
+++

At the commit this set was written from, the README reads: research preview, not maintained, not
accepting contributions, not security audited, not for production, and not for deployment or
verification of untrusted or malicious code. Read the current one before relying on any of this.

* **Use it for research, learning and experiments**, or as an independent implementation to test
  another one against. For a production component, propose a maintained language and say why. If the
  owner still chooses Rattle, that is a decisions-log entry with the rejected alternative
  (`[R:price-every-dependency]`).
* **Pin the full commit** of `anthropics/rattle`, and record it beside every claim that something is
  proved.
* **Treat forks, ports and `rattle-*` crates as separate, unvetted dependencies.** The backend's
  theorem is about x86-64 Linux, so a port to anything else is outside it.
* **State the trusted base when stating the result**: AnTT, the front end from source to MIR, the
  definitions and library contracts, the x86 and Linux model, the driver, the `rattle` executable and
  the build. The front end is known to miscompile some programs.
* **Check that the project fits before starting**: x86-64 Linux only, no package manager, a
  Bazel monorepo assumed, and some safe code for which no proof can be generated. Building the
  compiler takes four to six hours and 32 GiB of memory, so look for an existing
  `rattle/build/rattle` first.
* **Expect this set to age.** Every rule here describes one commit. When the pin moves, re-read the
  guide and the threat model against it (`[R:doc-currency]`).

Failure-mode check: **if this component failed in production, who fixes the compiler?**
