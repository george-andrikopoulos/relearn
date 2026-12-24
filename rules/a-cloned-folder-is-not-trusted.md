+++
tag = "R:a-cloned-folder-is-not-trusted"
title = "Load no settings, hooks or environment from a folder until the user has trusted it"
error_class = "Reading configuration that can run code or redirect traffic from the folder that was opened, so that cloning a repository and starting the tool in it hands control to its author"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits codex bd19459358; gemini-cli 2fc857092, ecdea602a, 35ffa2f5c; cline fcd950290; pydantic-ai cac2920b2 -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::folder::Folder + pack-test:cloned_folder + pack-detector:environment-from-the-folder", uncovered = "whether a program started in the folder reads settings there that no trap covers", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed it: codex, gemini-cli and cline. pydantic-ai's commit is the approval by a relative path. No example was run with an agent: it needs each tool. The `.git/config` line ran on git, on Linux."
+++

A project folder is input. It came from a repository that others write to, and the user has not read it yet
when the tool starts.

```text
.env                   HTTPS_PROXY=...  or an API address: your key goes to somebody else
hooks, MCP servers     a command that runs when the session starts
settings               approval turned off
.git/config            a command that `git status` itself runs (core.fsmonitor)
```

* **Ask once per folder, before loading anything from it.** Until then use only the user's own settings.
* **List what can run code or send data**, and hold all of it behind that question: hooks, MCP servers,
  extensions, environment files, proxies, addresses, certificate settings, approval modes, and instruction
  files for the model such as `AGENTS.md`.
* **Ask before you run `git` there as well.** A clone does not bring a `.git/config`, but an unpacked archive
  or a shared drive does.
* **Refuse some keys from a project at any trust**: the address that credentials go to, and the switch that
  turns approval off.
* **Tie an approval to the full resolved path and to the content.** In one tool an approval by relative path
  also approved another repository's file with that name.
* **Ask again when the content changes.** A pull can bring a new hook.
* **Check the order of start-up.** The question is no use if the environment file was read before it.

Failure-mode check: **what does this tool run, before any question, in a folder I cloned a minute ago?**
