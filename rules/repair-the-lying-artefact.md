+++
tag = "R:repair-the-lying-artefact"
title = "Repair the artefact that made the false claim, not only the doc about it"
error_class = "Closing an incident by writing or correcting prose while the artefact that actually misled — a script's printed path, a status line, a generated header, a success message, an always-loaded instruction file — goes on emitting the same false claim, so the defect stays fully operational behind a note (a doc paragraph, a memory scoped to one project) that makes it look handled"
home = { kind = "global" }
created = "2026-08-24"
origin = "mined"
status = { kind = "active" }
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

When an incident traces to a false claim, find the artefact the person was actually
reading at the moment they were misled, and repair **that** first. Usually it is not the
document — it is something that printed during the work: a script's final "Binary:" line,
a deploy script's success message, a generated file's header, a status endpoint, a test
name. A document is consulted; an artefact is *emitted at you* while your attention is on
the task. That asymmetry decides who gets believed.

For a model, an always-loaded instruction file is that artefact: it is emitted into every
session whether or not anyone opens it. Finding a false claim there and writing the
correction into a memory, a note or one project's file leaves it lying everywhere else —
fix the instruction file itself.

A doc and a script disagreeing is not a tie. People run the script. Correcting the doc and
stopping there leaves the defect fully operational and adds a paragraph that makes it look
handled — the worst of both, because the next occurrence now has a written warning standing
over it as evidence that someone already dealt with this.

Apply the test before closing: **could the same person be misled again in exactly the same
way without ever opening the document I just fixed?** If yes, the fix has not landed. Ask
also what else in the repo asserts this same fact — a README snippet, a CI summary, a
printed usage line — because a claim usually has more than one mouth.

Then push it down a layer rather than restating it: make the artefact *derive* what it
reports instead of asserting it (resolve the path, stat the file, read the version it
actually built), and add the mechanical check that fails any future artefact making the
unresolved claim. Deriving beats asserting for the same reason
`[R:prefer-by-construction]` prefers designs to guards — a derived claim cannot drift from
what it describes, so it cannot go stale the way `[R:doc-currency]` describes.

This is the reporting half of `[R:verify-through-production-path]`. That rule says to
exercise the real channel; this one says the real channel must also tell the truth about
what it produced — verifying through a production path that reports a path it never
resolved proves nothing.
