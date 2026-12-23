+++
tag = "R:a-forks-code-never-runs-with-your-secrets"
title = "Code from a fork runs without your secrets and without a token that can write"
error_class = "Running a workflow with the base repository's secrets and write token on code taken from a pull request, so anybody who opens one can use them"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits langchain 1a95252f0; grafana cd5c383c0a; prisma e58b9dacd; checkout f9e715a -- read 2026-12-23"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had left the trigger or forbidden it, and GitHub's own checkout action now refuses the combination. No example was run: it needs a repository on GitHub."
+++

On GitHub, `pull_request` from a fork gets no secrets and a token that only reads. `pull_request_target` and
`workflow_run` get both, because they are meant to run your code and not theirs.

```yaml
on: pull_request_target
steps:
  - uses: actions/checkout@<commit>
    with: { ref: "${{ github.event.pull_request.head.sha }}" }   # their code
  - run: npm ci && npm test                                      # with your token
```

* **Use `pull_request` for everything that builds, tests or lints.** One project had chosen the other for
  its lint job.
* **Split a job that needs both.** The first half runs on `pull_request` and only stores the number of the
  request. The second, on `workflow_run`, has the token and never touches the fork's files.
* **Treat what the first half stored as input.** Check that a number is a number before using it.
* **Building is running.** An install script, a test, a build file or a linter's configuration is code.
* **A job on `pull_request_target` that checks nothing out is fine**: one that sets a label needs the right
  to write and no files. Give it that permission only.
* **Forbid the trigger with a check** that has a short list of exceptions. Prisma has such a check.

Failure-mode check: **which workflow of mine runs a file that a stranger can change, and what is in its
environment?**

The token's size is `[R:a-grant-is-derived-from-use]`. A title spliced into `run:` is
`[R:never-build-a-command-from-text]`.
