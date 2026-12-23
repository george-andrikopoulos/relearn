+++
tag = "R:repository-private-by-default"
title = "A repository is created private; going public is an explicit decision"
error_class = "Creating a repository public by default, so it is published by omission rather than by decision, and the publication cannot be undone"
home = { kind = "domain", name = "disclosure" }
created = "2026-09-20"
origin = "codified"
status = { kind = "partial", by = "hook:no-public-repo-create + pack-detector:ask-before[public-repository] + pack-detector:ask-before[made-public]", uncovered = "a create typed at a shell prompt, through the web UI or through the REST API -- the hook reads written files, not commands", date = "2026-11-02" }
incident = "Codification-dated, not single-incident: written down 2026-09-20 from a standing practice that had lived in a conditionally-loaded skill alongside two disclosure rules that were demonstrably not in force, and was rehomed with them. The practice predates the corpus: every repository is created private and going public is an explicit decision, with one sanctioned public exception maintained deliberately. It is codified rather than mined because no incident is needed to see the asymmetry -- publishing is a one-way door and privacy is not -- and because the two rules it was rehomed beside supply the evidence for what a conditionally-loaded policy is worth."

[[detector]]
name = "no-public-repo-create"
engine = "line-regex"
pattern = 'gh repo create .*--public|gh repo edit .*--visibility[= ]public|visibility[[:space:]]*=[[:space:]]*"public"'
comment = "#"
allow = "allow:public-repo"
files = ["**/*.sh", "**/*.bash", "**/*.ps1", "**/*.py", "**/*.tf", "**/*.yml", "**/*.yaml", "**/Makefile", "**/justfile"]
events = ["claude-code-pre-tool-use"]
action = "block"
message = "This creates or flips a repository to public. Publication has no undo, so it is a decision somebody names, not a default a script carries. Create it private; if this repository is a named public exception, mark the line with the override token and say which exception."

[[detector.fixture]]
path = "scripts/bootstrap.sh"
input = 'gh repo create my-tool --public --source . --push'
expect = "hit"

[[detector.fixture]]
path = "scripts/bootstrap.sh"
input = 'gh repo edit my-tool --visibility public --accept-visibility-change-consequences'
expect = "hit"

[[detector.fixture]]
path = "infra/repos.tf"
input = '  visibility = "public"'
expect = "hit"

[[detector.fixture]]
path = "scripts/bootstrap.sh"
input = 'gh repo create my-tool --private --source . --push'
expect = "clean"

[[detector.fixture]]
path = "scripts/bootstrap.sh"
input = '# never: gh repo create my-tool --public'
expect = "clean"

[[detector.fixture]]
path = "scripts/bootstrap.sh"
input = 'gh repo create my-tool --public --source . # allow:public-repo: the sanctioned public mirror'
expect = "clean"

[[detector.fixture]]
path = "README.md"
input = 'gh repo create my-tool --public'
expect = "clean"
+++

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
