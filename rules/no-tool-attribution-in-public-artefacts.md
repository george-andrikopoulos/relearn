+++
tag = "R:no-tool-attribution-in-public-artefacts"
title = "Tool attribution is off by decision and verified, never off by assumption"
error_class = "Assuming the authorship or attribution metadata a tool inserts by default is off, without reading the default, so a commit trailer, generated header or document property reaches a published artefact; a disclosure policy is breached by omission, and the artefact is public before anyone notices"
home = { kind = "domain", name = "disclosure" }
created = "2026-09-20"
origin = "mined"
status = { kind = "partial", by = "hook:no-tool-attribution", uncovered = "trailers passed inline to git commit, the tool's own attribution setting, document metadata, and history already pushed", date = "2026-11-02" }
incident = "2026-09-20. A standing house rule forbids tool attribution in commits, tracked files and release artefacts. Measured across two repositories on this machine: 72 commits carry an assistant `Co-Authored-By` trailer and 67 of them are already pushed. The rule was not weakly enforced; it was not in force at all, for two reasons that compound. First, it lived only in a skill that loads when a particular vault workflow loads, so it was absent from every session that did not touch that vault -- a configuration-dependent home for an organisation-level disclosure policy. Second, and worse, the always-loaded layer carried a sentence reading \"Attribution disabled globally via settings.json\", and that setting does not exist in the file: the key is absent, the default is on, and nothing ever read the state the sentence asserted. An audit on 2026-08-16 had recorded zero such trailers, which was true of that day and was then carried forward as though it described the configuration. Both halves were found only because a rehoming task made someone open the file the sentence named. The commits cannot be unpublished; history rewriting is the only remedy for the 67 and it is not a cheap one."

[[detector]]
name = "no-tool-attribution"
engine = "line-regex"
pattern = '^[Cc]o-[Aa]uthored-[Bb]y: .*([Cc]laude|anthropic\.com)|^Claude-Session: |Generated with \[?Claude Code'
allow = "allow:attribution"
files = ["**"]
events = ["claude-code-pre-tool-use", "git-pre-commit"]
action = "block"
message = "This line is tool attribution: a co-author trailer, a session link or a generated-with banner. It travels with whatever the file becomes, a commit message, a PR body or a published page. Remove it. A document that quotes the form as an example marks the line with the override token."

[[detector.fixture]]
path = "msg.txt"
input = 'Co-Authored-By: Claude <noreply@anthropic.com>'
expect = "hit"

[[detector.fixture]]
path = "pr-body.md"
input = 'Claude-Session: https://claude.ai/code/session_0000'
expect = "hit"

[[detector.fixture]]
path = "README.md"
input = 'Generated with [Claude Code](https://claude.com/claude-code)'
expect = "hit"

[[detector.fixture]]
path = "msg.txt"
input = 'Co-Authored-By: A Person <person@example.com>'
expect = "clean"

[[detector.fixture]]
path = "docs/policy.md"
input = 'Count the trailer with git log and a trailers format, not by grepping the message.'
expect = "clean"

[[detector.fixture]]
path = "docs/policy.md"
input = 'Co-Authored-By: Claude <noreply@anthropic.com> <!-- allow:attribution -->'
expect = "clean"

[[detector.fixture]]
path = "hooks/test-detectors.sh"
input = 'Generated with [Claude Code](https://claude.com/claude-code)'
expect = "hit"
+++

Attribution a tool inserts on your behalf is **off by decision and verified**, never off by
assumption. The default is on, and the artefact is published. Commit trailers, generated-file
headers, document properties and export metadata come from tooling that defaults to identifying
itself.

```
git log --format='%(trailers:key=Co-Authored-By)' | grep -c 'Co-Authored-By:'   # the field
git log --grep='Co-Authored-By' --oneline | wc -l                              # the text: over-counts
```

* **Turn the setting off, and read the setting.** Where a disclosure policy forbids attribution,
  nobody's intention to comply satisfies it. The setting being off satisfies it, together with
  someone having read the setting rather than a sentence about it.
* **Name the key, and read the key.** A note saying it is disabled is not the disabling. This
  failure mode is specific, and it is worse than simple omission. A line in an always-loaded
  document asserting *"attribution is disabled globally in the config"* ends the inquiry for every
  reader who meets it. That includes the reader who would otherwise have checked.
  `[R:guarantee-needs-a-reader]` is the general form.
* **Check the artefact, not the intention**: the real history, the generated header in a real
  output file, the document properties of a real export. A policy of this kind is falsifiable in
  one command. Until that command has run, the compliance position is unknown rather than good.
* **Count the field, not the text.** Otherwise the count is wrong the moment you write about it.
  A search for the literal string matches prose that *mentions* it: this rule, the commit that
  fixed it, the incident note. The instrument inflates exactly as the subject gets discussed
  `[R:detector-excludes-own-definitions]`. Ask git for the parsed trailer, as above, instead of
  grepping the message. Measured on the day this rule was written, the two disagreed by two. The
  gap was widening with every commit describing the problem.
* **Read an audit as a measurement of a day, not a description of a configuration.** "Zero found
  on the 16th" is a fact about the 16th. It becomes a false claim the moment it is carried forward
  as though it described a setting `[R:check-the-claim-you-inherit]`.
* **Fix the default before the next push.** Publication is the boundary that matters. A trailer
  in an unpushed commit is an edit. The same trailer pushed is a disclosure that deletion does not
  undo, because clones, forks and mirrors do not take the deletion with them.
* **Treat the already-published set as a separate decision, with its own cost.**

Failure-mode check, for any tool that can sign its own work: **what would I see if this were on,
and have I looked at that rather than at a document about it?**
