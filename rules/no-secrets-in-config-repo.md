+++
tag = "R:no-secrets-in-config-repo"
title = "Keep secret-bearing, machine-local config out of a shared config repo"
error_class = "Committing secret-bearing or machine-local files to a repository of shareable configuration, which leaks secrets and pins one machine's state into shared history"
home = { kind = "project", path = "stochos-lab" }
created = "2026-08-13"
origin = "mined"
status = { kind = "partial", by = "gate:listed-file-staged + pack-detector:gitleaks", uncovered = "a secret inside a tracked, whitelisted file, a secret-bearing file not on the machine-local list, and a commit made with --no-verify", date = "2026-11-02" }
incident = "stochos-lab operating model, tagged [R:no-secrets-in-config-repo] there. The config repo versions shareable wiring (e.g. hook registration) but must never commit settings.json, settings.local.json, or .credentials.json: the permission allowlist is machine-local and secret-bearing. The wiring is versioned separately from the secrets so the shareable half can be tracked without dragging the secret half into history."

[[detector]]
name = "listed-file-staged"
engine = "listed-path"
files = ["**"]
events = ["git-pre-commit"]
action = "block"
message = "This path is on this clone's machine-local list of files that must never be committed: secret-bearing or machine-specific configuration. Unstage it with git restore --staged, and keep it out of the index. The list itself is never committed; it is named per clone with git config --local relearn.listed-file-staged.list."

[[detector.fixture]]
path = "config/local-secrets.toml"
list = ["config/local-secrets.toml", "machine.env"]
expect = "hit"

[[detector.fixture]]
path = "machine.env"
list = ["config/local-secrets.toml", "machine.env"]
expect = "hit"

[[detector.fixture]]
path = "config/shared.toml"
list = ["config/local-secrets.toml", "machine.env"]
expect = "clean"

[[detector.fixture]]
path = "nested/machine.env"
list = ["config/local-secrets.toml", "machine.env"]
expect = "clean"
+++

A repository of shared configuration sits beside files that look like configuration and must not be
shared.

* **Keep credentials, permission allowlists and per-machine settings out of the repository**, even
  (especially) when it is otherwise a config repository.
* **Version the shareable wiring in a file of its own**, separate from the secrets, so tracking the
  first never commits the second.
* **Rotate a secret that reached history.** Deleting it from the tree leaves it in every clone.

Failure-mode check: **could I publish this file as it stands, and would it be right on another
machine?**
