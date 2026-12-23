+++
tag = "R:a-verdict-is-of-the-sources-it-read"
title = "Rebuild clean, from sources nobody edited during the build, before relying on a verdict"
error_class = "Trusting a verdict produced while a source file was being saved, from a cache shared with people or jobs you do not trust, or from hand-run prover steps over moved or stale files -- so the executable is certified against text that is not the text in the commit, a kind of fault this prover's authors have used to verify a false contract"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), README.md (Security considerations), rattle/docs/THREAT_MODEL.md (Known holes) and rattle/docs/THREAT_MODEL_DETAILS.md (The adversary) -- read 2026-12-21"
status = { kind = "partial", by = "pack-detector:verdict.sh, a dirty tree + pack-detector:verdict.sh, a file saved during the build", uncovered = "whether the build cache is shared with someone you do not trust", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The threat model reports using a stale-file fault to verify a false contract by running the prover's steps by hand, says the ways found are now refused or visible, and says there may be others. An agent that edits while a build runs in the background is a likely way to meet the edit-during-build case, which applies under Bazel too."
+++

A proof checker is only as good as the files it was shown. Several known holes are about **which**
files those were:

* **Do not edit during a verifying build.** A file saved while it is being verified can get a verdict
  for its earlier text, under Bazel too. If it happened, delete the build's outputs and caches and
  build again. An agent with a build in the background waits for it, or works in another worktree.
* **Take the verdict that counts in CI**, from a clean checkout of the commit that nothing else
  writes to.
* **Never share AnTT's or Bazel's cache with a party you do not trust.** A forged entry is not
  defended against. Nor is a hostile Bazel module: any module you depend on can change the rules or
  the checked results, even if you use none of its targets.
* **Verify through Bazel, not by running the prover's steps by hand.** The authors know of no
  stale-file fault under Bazel. By hand, after changing or moving anything in a library, delete
  every checked file and each step's `.cache` folder, and rebuild every step.
* **Copy an untrusted library's files under your own build file** rather than depending on its
  module.
* **Record the toolchain's commit with the verdict**, and re-verify after moving it.

This is `[R:anchor-outside-the-checked-partys-reach]` for a build cache: whoever can write it can
write the answer.

Failure-mode check: **from which commit, which toolchain commit and which cache did this verdict
come?**
