+++
tag = "R:a-forks-code-never-runs-with-your-secrets"
title = "Code from a fork runs without your secrets and without a token that can write"
error_class = "Running a workflow with the base repository's secrets and write token on code taken from a pull request, so anybody who opens one can use them"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits dgraph 4543aab; boa c9aaad1; cue 61bcbc9; materialize deb8d58a; langchain 1a95252f0; grafana cd5c383c0a; prisma e58b9dacd; checkout f9e715a -- read 2026-12-23"
status = { kind = "partial", by = "lint:fork-code-with-secrets + lint:zizmor:dangerous-triggers", uncovered = "a fork's code fetched in a `run:` step, its artifact, and a line with an ignore comment", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had run a request's code under the trigger and stopped: dgraph on a machine of its own, boa, and cue, which had approved each run by hand. The others ran no code of the fork: grafana and materialize moved because GitHub blocks the trigger, langchain because its tests did not test the request, prisma has a check that forbids it, and GitHub's own checkout action now refuses the combination. No example was run: it needs a repository on GitHub."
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
* **Treat what the first half stored as input.** A request can change the first half itself, and a number
  that is a number may name another request. Find the request from the run's own commit, and read its labels
  and state from the API.
* **Give a machine of your own to no fork**, under either trigger. What one run leaves there, the next finds.
* **Building is running.** An install script, a test, a build file or a linter's configuration is code.
* **A job on `pull_request_target` that checks nothing out is fine**: one that sets a label needs the right
  to write and no files. Give it that permission only.
* **Forbid the trigger with a check** that has a short list of exceptions. Prisma has such a check.

Failure-mode check: **which workflow of mine runs a file that a stranger can change, and what is in its
environment?**

The token's size is `[R:a-grant-is-derived-from-use]`. A title spliced into `run:` is
`[R:never-build-a-command-from-text]`.
