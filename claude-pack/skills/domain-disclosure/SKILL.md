---
name: domain-disclosure
description: "Engineering discipline for working in disclosure. Covers: report the hit not the match; employer identity not in public artefacts; names travel with the quote; no tool attribution in public artefacts; repository private by default"
---

# domain: disclosure rules

## An employer name, internal product name or role title never reaches a public artefact [R:employer-identity-not-in-public-artefacts]

> Partly enforced by gate:scripts/no-banned-names.sh; role titles and names not on the list, and any repository without the gate is held by this instruction alone.

An employer's name, an internal product name and a role title never reach an artefact with a
public audience. That audience includes a repository and its history, a paper, a talk and an
issue.

* **Check what the history contains, not only the file.** The artefact is wider than the file. A
  repository publishes its history, not its working tree. Branch names, commit messages, commit
  *trees*, tags, issue text and release notes all travel. A name removed from `main` today is
  still in the clone somebody took last month. Fix the working tree if you like; the honest
  question is what the history contains.
* **Keep the protected list out of the repository, and have the gate read it from outside.** The
  list is machine-local, and that is not an oversight. A committed list of terms to avoid is a
  published list of the things being protected. A short name normalises to a handful of
  characters, so publishing the salt publishes the name.
* **Make a gate with no list fail, not pass.** A disarmed detector reporting clean is worse than
  no detector, because it ends the inquiry `[R:guarantee-needs-a-reader]`.
* **Report a location and a length, never the match.** The output of a search for a protected
  name is another copy of it. The copy can be in the matched text, a context line, a path whose
  last component *is* the name, or an error message. `[R:report-the-hit-not-the-match]` is the
  authority; this rule is the reason it matters here.
* **Home this policy in the layer that loads for every session in every repository.** A
  conditionally-loaded home does not hold it. A disclosure rule that is in force only when some
  unrelated workflow happens to load is in force on the days you did not need it. The specialised
  home keeps a pointer `[R:one-home-per-rule]`.
* **Treat every quotation as a leak path.** Quoting is the leak nobody plans. An incident
  description, a paper, a talk and a bug report each copy text *out* of the repository that was
  protecting it. The text lands in one whose detector has never heard of the term
  `[R:names-travel-with-the-quote]`.

Failure-mode check, before any artefact becomes public: **does the history contain it, and which
repository's detector covers the destination?** If the answer to the second is the repository the
text came from, nothing covers where it is going.

## Quoting an incident carries its names past the gate that was holding them [R:names-travel-with-the-quote]

> Partly enforced by test:every_authored_field_that_travels_is_offered_to_the_scan; identifiers not on the list is held by this instruction alone.

A detector for private identifiers is scoped to a tree. It is a list of names somebody
enumerated, matched against the files of one repository, and it is correct exactly there. Every
quotation moves content across that boundary, and none of it moves the check. The identifier may
be a product name, a customer, a hostname or a path.

```text
Source:       a private repository with a working detector for the name, green throughout
Quotation:    the name, copied verbatim into a rule's incident field in a public repository
Destination:  no gate for the name, which is in the public repository's history
```

* **Before an incident, a log line, a trace or a path leaves the repository that holds it, scan
  the destination with the source's own detector.** The destination's detector does not know the
  name. The paper, the public rule corpus, the issue comment and the conference slide each inherit
  the source's *names* and none of its *gates*. The source stays green, because nothing about it
  changed.
* **Expect the leak where the discipline is working.** A rule with no provenance cannot be
  audited, so the incident narrative is mandatory. A narrative is verbatim by nature, because the
  specifics make it interpretable. The very field that makes a correction durable is the one that
  carries the name out.
* **Put the check at the boundary the content crosses**: the publication, not the repository.
* **Where the destination is public, keep the matcher in the artefact and the list outside
  it.** The term list usually cannot be committed alongside: a salted digest of a short name is a
  few million candidates, and publishing the list discloses what it detects.
* **Make the absence of the list an ERROR, not a pass.** Otherwise the gate arrives disarmed and
  reports the same green as a clean tree `[R:guarantee-needs-a-reader]`.

Failure-mode check, before anything private is quoted anywhere: **which repository's detector
covers the file I am about to write into?** If the answer is the repository the quotation came
FROM, nothing covers the destination.

* `[R:report-the-hit-not-the-match]` is the sibling: it governs the moment a search prints what
  it found. That one is about output. This one is about content coming to rest in a second
  artefact, where it is committed, pushed, indexed and mirrored. The identifier is the same and
  the surface differs. The fixes do not substitute for one another.

## Tool attribution is off by decision and verified, never off by assumption [R:no-tool-attribution-in-public-artefacts]

> Partly enforced by hook:no-tool-attribution; trailers passed inline to git commit, the tool's own attribution setting, document metadata, and history already pushed is held by this instruction alone.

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

## Report the hit, never the match [R:report-the-hit-not-the-match]

> Partly enforced by hook:banned-name-in-output; a secret that is neither on a banned-terms digest list nor in a file named on the machine's secret-files list -- a generated value the operator never listed, or one that appears JSON-escaped; output of a tool outside the hook's matcher, such as Read; and, for everything the hook does cover, the first printing, because it runs after the tool and can only stop the leak being repeated is held by this instruction alone.

> Has recurred 2 time(s) since it was written; most recently 2026-12-01.

When you search for a thing whose whole problem is that it exists, your search output is another
copy of it. The thing may be a secret, a credential, a banned name or someone's personal data.

```text
Leaks:  print the parent path of each match instead of the match. Where a directory's own
        name is the protected one, that path discloses it.
Leaks:  sed 's/secret/<redacted>/' over the text. When the pattern misses, the secret
        prints, looking redacted.
Safe:   report a location, a count and a length. Print nothing from the text.
```

* **Report location, count and length.** Never print the matched text, or any field that can
  contain it.
* **Check every field before the output leaves your hands.** The fields include the path, the
  parent directory, the filename, a context line, an error message and a commit summary. If you
  cannot answer for one of them, drop that field. A path whose last component IS the name defeats
  a redaction that prints the parent. `find | xargs` prints the path whole.
* **Hold ad-hoc work to this exactly as you hold a committed detector.** The ad-hoc half is the
  half that fails. A one-off shell pipeline, a `grep -o`, a loop written to answer one question
  and the sentence you type afterwards are all publication surfaces. So is the transcript. A
  carefully built scanner in the same repository does not cover you; it covers its own output.
* **Compute counts and lengths from the text, and print nothing from it.** A redaction by
  substitution does not drop the field. `sed 's/secret/<redacted>/'` over text that can hold the
  secret fails open the moment its pattern misses. Another encoding, an escape or a line wrap is
  enough. The secret then reaches the transcript looking redacted.

Failure-mode check: **for every field I am about to print, can the thing I am hiding be inside
it?**

* `[R:detector-excludes-own-definitions]` is a sibling, deliberately not merged. It is the
  false-positive half of self-reference: a check that matches its own text is always red, gets
  muted, and leaves the system looking guarded. This rule is the disclosure half. The shape is the
  same, the failure is opposite, and the fixes differ: strip comments there; never emit the match
  here.
* `[R:names-travel-with-the-quote]` is the third face of the same identifier: not printing it,
  but writing it down somewhere with a wider audience.

## A repository is created private; going public is an explicit decision [R:repository-private-by-default]

> Partly enforced by hook:no-public-repo-create; a create typed at a shell prompt, through the web UI or through the REST API -- the hook reads written files, not commands is held by this instruction alone.

A new repository is created **private**. Going public is a decision somebody takes, states and
can point at. The asymmetry is the whole argument: one default has an undo, and the other has not.

```text
Default:    gh repo create my-tool --private --source . --push
Exception:  gh repo create my-tool --public --source . # allow:public-repo: the sanctioned public mirror
```

* **Pass the visibility flag explicitly at creation, rather than auditing visibility
  afterwards.** Default-public is publication by omission. By the time anyone notices, the
  decision is taken, by whoever typed the create command fastest.
* **Treat the two defaults as unequal.** They are not symmetric choices with different odds.
  Making a private repository public is reversible only in the sense that matters least: the
  button flips back, and the clones, forks, mirrors and archived crawls do not. Making a public
  repository private does not unpublish it.
* **Name each exception, and say why.** Where a repository is genuinely meant to be public, say
  which one it is. "This one is public" is then a fact a reader can check. Without the name, it is
  a state somebody assumes was intended.
* **Before any visibility change, check the history, not the tip.** The history is the artefact.
  A repository that goes public publishes every commit tree, message, branch name and tag.
  `[R:employer-identity-not-in-public-artefacts]` says what to check for. A detector that has no
  list must fail, not pass.

Failure-mode check, at creation: **did I choose this visibility, or accept it?**

<!-- relearn:generated v0.1.0 sha256=3b8d8c00519b1c3693e52935580d7605da787c7ccafd1184a06675021d3a6717 rules=R:employer-identity-not-in-public-artefacts,R:names-travel-with-the-quote,R:no-tool-attribution-in-public-artefacts,R:report-the-hit-not-the-match,R:repository-private-by-default -- DO NOT EDIT; regenerate with `relearn build` -->
