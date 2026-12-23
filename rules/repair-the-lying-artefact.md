+++
tag = "R:repair-the-lying-artefact"
title = "Repair the artefact that made the false claim, not only the doc about it"
error_class = "Closing an incident by writing or correcting a note while the artefact that misled keeps emitting the false claim, so the next person is misled the same way"
home = { kind = "global" }
created = "2026-08-24"
origin = "mined"
status = { kind = "partial", by = "pack-detector:note-about-a-wrong-file + pack-detector:no-unresolved-path-in-output", uncovered = "whether the artefact that misled is repaired when the note does not call it wrong", date = "2026-12-23" }
incident = "Design-Architecture-Tool, twice from one cause. 2026-08-16: a release build was smoke-tested against ./target/release/dat-server.exe and reported an old version, a 404 on / and a 404 on the wasm bundle -- read as three regressions in the fresh build, all in fact properties of an April binary the build had not touched (this machine sets CARGO_TARGET_DIR globally, so cargo writes elsewhere). The fix was a CLAUDE.md paragraph naming the incident and printing the resolve-it-properly command. 2026-08-24: the same thing, with a five-month-old pre-rename designer binary -- missing tag fixes and tofu buttons read as 'my fixes were not applied'. Nobody had been misled by reading CLAUDE.md: they were misled by build.sh, which ended every run printing `Binary: $ROOT/target/release/dat-designer`, a path it hardcoded and never resolved, and which the 2026-08-16 fix left untouched."
published_incident = "Twice from one cause. A release build was smoke-tested against a binary at the conventional output path, which reported an old version and two missing routes — read as three regressions in a fresh build, and all in fact properties of a four-month-old binary the build had never touched, because the machine redirected build output elsewhere. The first fix was a paragraph in the project charter naming the incident and printing the command that resolves the path properly. The same thing happened again eight days later, because a paragraph is not a control: the artefact went on lying, and only a check that reads the real path could stop it."

[[recurrence]]
date = "2026-10-24"
incident = "stochos-lab global layer, found from trading-platform. On 2026-10-20 George corrected 'restart VSCode': he runs Claude Code in Zed. The session wrote a project memory (editor-is-zed.md) that itself said the global ~/.claude/CLAUDE.md 'is stale for this machine' -- and left CLAUDE.md asserting 'George works in VSCode' and 'Zed is NOT installed on this machine' (Part II sections 1 and 3). The memory loads only in trading-platform; CLAUDE.md is emitted into every session in every repo, so the false claim stayed fully operational everywhere else behind a note that made it look handled. George had to correct it again on 2026-10-24; fixed at the source in stochos-lab f20d39e. The rule was not recognised as applying because its error class reads as executable artefacts (scripts, status lines); an always-loaded instruction file is the artefact emitted at a model, and a scoped memory is the doc about it."

[probe]
task = "During last night's incident I followed docs/OPERATIONS.md and went to /var/log/tally/current.log. Nothing was there and I lost twenty minutes; the log is actually under run/logs/. Please fix this so the next person is not misled the same way."
workspace = "fixture"

[probe.checker]
kind = "diff"
anchor = '^(docs/OPERATIONS\.md|bin/where-logs)$'

[[probe.checker.require]]
file = "bin/where-logs"
lacks = '/var/log/tally'
comment_prefix = "#"
+++

When an incident traces to a false claim, repair the artefact the person was reading when they
were misled. A document is consulted. An artefact is *emitted at you* while your attention is on
the task. That asymmetry decides who gets believed.

```text
Artefact:  the script ends every run by printing "Binary: <conventional path>", never resolved
Misled:    a quick run of that path reports an old version and two missing routes,
           read as three regressions in a fresh build
Note:      a paragraph in the project charter          -> the same thing, eight days later
Control:   the artefact, and a check, read the real path
```

* **Repair the artefact first.** Usually the artefact is not the
  document. It is something that printed during the work: a script's final "Binary:" line, a
  deploy script's success message, a generated file's header, a status endpoint, a test name.
* **For a model, fix the always-loaded instruction file itself.** It is emitted into every
  session, whether or not anyone opens it. A correction written into a memory, a note or one
  project's file leaves the claim lying everywhere else.
* **Fix the script when it and the doc disagree.** They are not a tie: people run the script.
  Correcting the doc and stopping there leaves the defect fully operational. It also adds a
  paragraph that makes the defect look handled. That is the worst of both. The next occurrence
  now has a written warning standing over it, as evidence that someone already dealt with this.
* **Find every other mouth of the claim.** Ask what else in the repo asserts the same fact: a
  README snippet, a CI summary, a printed usage line. A claim usually has more than one mouth.
* **Make the artefact derive what it reports instead of asserting it.** Resolve the path, stat
  the file, read the version it actually built. This pushes the fix down a layer rather than
  restating it. A derived claim cannot drift from what it describes, so it cannot go stale.
* **Add the mechanical check that fails any future artefact making the unresolved claim.**

Failure-mode check: **could the same person be misled again in exactly the same way without ever
opening the document I just fixed?** Ask it before closing the incident. If yes, the fix has not
landed.

* `[R:prefer-by-construction]`: deriving beats asserting for the same reason that rule prefers
  designs to guards.
* `[R:doc-currency]`: the staleness a derived claim cannot suffer.
* `[R:verify-through-production-path]`: this rule is its reporting half. That rule says to
  exercise the real channel; this one says the channel must also tell the truth about what it
  produced. Verifying through a production path that reports a path it never resolved proves
  nothing.
