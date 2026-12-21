+++
tag = "R:names-travel-with-the-quote"
title = "Quoting an incident carries its names past the gate that was holding them"
error_class = "Copying a private identifier (a product name, a customer, a hostname, a path) out of the repository that protects it into an artefact with a wider audience (a public rule corpus, a paper, an issue, a talk), while the source's detector stays correct and green, because a gate belongs to a repository and the quotation travelled without it"
home = { kind = "domain", name = "disclosure" }
created = "2026-09-06"
origin = "mined"
status = { kind = "partial", by = "test:every_authored_field_that_travels_is_offered_to_the_scan", uncovered = "identifiers not on the list", date = "2026-11-02" }
incident = "relearn, 2026-09-06. An employer-owned product name was found in this public repository: once in `rules/repair-the-lying-artefact.md`, in the `incident` field, and twice in `TODO.md`. It was present in all 52 commit trees, in TODO.md since the first commit. Design-Architecture-Tool -- the repository the incident was quoted FROM -- has had a working detector for exactly this name since its M33-A4, salted digests read by `the_repository_contains_no_banned_name` on every push. That gate was green throughout and could not have helped: it scans its own tree. The name did not escape a control, it was carried past one, by the act of writing an incident down somewhere else. Found by a PostToolUse output hook firing on an unrelated read of the rule file, not by any check either repository owned."
published_incident = "A protected product name was found in a public repository: once inside a rule's incident field, where it had been quoted verbatim from a private session in another repository, and twice in a planning document, present in every commit tree since the first. The repository the quotation came FROM had a working detector for exactly that name, green throughout, and it could not have helped: a gate scans its own tree. The name did not escape a control, it was carried past one, in a quotation copied into a repository with no such gate."
+++

A detector for private identifiers is scoped to a tree. It is a list of names somebody
enumerated, matched against the files of one repository, and it is correct exactly there. Every
quotation moves content across that boundary, and none of it moves the check.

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
