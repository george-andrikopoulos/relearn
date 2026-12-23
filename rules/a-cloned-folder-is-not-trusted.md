+++
tag = "R:a-cloned-folder-is-not-trusted"
title = "Load no settings, hooks or environment from a folder until the user has trusted it"
error_class = "Reading configuration that can run code or redirect traffic from the folder that was opened, so that cloning a repository and starting the tool in it hands control to its author"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits codex bd19459358, db3834733a; gemini-cli 2fc857092, ecdea602a, 35ffa2f5c; cline fcd950290; pydantic-ai cac2920b2 -- read 2026-12-23"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four projects had fixed it. No example was run: it needs each tool."
+++

A project folder is input. It came from a repository that others write to, and the user has not read it yet
when the tool starts.

```text
.env                   HTTPS_PROXY=...  or an API address: your key goes to somebody else
hooks, MCP servers     a command that runs when the session starts
settings               approval turned off
```

* **Ask once per folder, before loading anything from it.** Until then use only the user's own settings.
* **List what can run code or send data**, and hold all of it behind that question: hooks, MCP servers,
  extensions, environment files, proxies, addresses, certificate settings, approval modes.
* **Refuse some keys from a project at any trust**: the address that credentials go to, and the switch that
  turns approval off.
* **Tie an approval to the full resolved path and to the content.** In one tool an approval by relative path
  also approved another repository's file with that name.
* **Ask again when the content changes.** A pull can bring a new hook.
* **Check the order of start-up.** The question is no use if the environment file was read before it.

Failure-mode check: **what does this tool run, before any question, in a folder I cloned a minute ago?**
