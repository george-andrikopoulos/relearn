+++
tag = "R:a-tools-failure-goes-back-to-the-model"
title = "Return a tool's failure as a result marked as an error, and read that mark"
error_class = "Raising a tool's failure as a protocol error or an exception, or reading a result without its error flag, so the model is never told and the run ends or goes on as if the tool had worked"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits typescript-sdk 7387c44b; github-mcp-server 272d160; mcp-go f6460bfe; OpenHands f8faa28bb; ai e63004b42; opencode 31a291bd03 -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::answer::Heard + pack-detector:a-failure-the-model-never-hears + pack-test:mcp_stdio:a_failure_is_a_result", uncovered = "whether the text of the failure tells the model what to do next", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five projects had fixed it: three where the tool answers, two where the answer is read. The commit of mcp-go changes an example program only. No example was run: the fault is in what two programs say to each other, and each commit shows it."
+++

A model can try again with a corrected argument, if it is told what was wrong. A protocol error goes to the
client program, and often no further.

```json
{ "result": { "isError": true,
              "content": [{ "type": "text", "text": "No file src/man.rs. Did you mean src/main.rs?" }] } }
```

* **Answer a failure inside the tool with a result that has `isError: true`**: a missing file, a refused
  argument, a 404 from a service.
* **Keep protocol errors for the protocol**: a request that does not parse, or an unknown tool. The MCP
  specification puts the unknown tool here. The TypeScript SDK answers it with `isError`, so a client reads
  both.
* **In the client, read `isError` before the content.** The transport says success either way. In one client
  a failed search was shown as a search with no results.
* **Write the text for the reader who will act on it**: what was wrong and what would be accepted.
* **Leave the internals out of it.** A stack trace or a query text goes to the log.

Failure-mode check: **if this tool fails, which words does the model see?**

For people the same split is in `[R:an-error-answer-hides-the-cause]`.
