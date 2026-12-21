+++
tag = "R:employer-identity-not-in-public-artefacts"
title = "An employer name, internal product name or role title never reaches a public artefact"
error_class = "Letting an employer's name, an internal product name or a role title reach a public artefact, where it is a disclosure exposure rather than a detail, and a later deletion does not reach the clones that already have it"
home = { kind = "domain", name = "disclosure" }
created = "2026-09-20"
origin = "mined"
status = { kind = "partial", by = "gate:scripts/no-banned-names.sh", uncovered = "role titles and names not on the list, and any repository without the gate", date = "2026-11-02" }
incident = "2026-09-05, and the reason this is a rule rather than a habit. An audit of a repository intended for publication found an employer-owned product name in the working tree and in 77 of its 106 commit trees. A sweep six weeks earlier had recorded an all-clear for exactly that question, and the all-clear was believed precisely because it was written down. The standing policy -- never an employer name, an internal product name or a role title in a public artefact -- existed the whole time, in a skill that loads only when a particular vault workflow loads, so it was absent from every session that did not touch that vault. An organisation-level disclosure policy homed behind a conditional load is a policy that applies on the days nobody needed it. The working tree was fixable in an afternoon; the 77 commit trees were not, because history is what publication actually distributes and a later deletion does not reach a clone."
+++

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
