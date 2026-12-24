+++
tag = "R:a-tool-answer-has-a-size-limit"
title = "Limit what a tool returns, and say in the answer that it was cut"
error_class = "Returning a whole file, log or query result from a tool with no limit on its size, so that one answer fills the model's context or the transport's buffer and the session cannot go on"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits mcp-go dd4fea07; fastmcp 30832ced, 83cd06b3; ai 85f3ff6d1; continue ee79bff04; codex be48ae396e; gemini-cli 46502ffb6 -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::answer::Answer + pack-property:test_an_answer_fits_on_the_wire + pack-test:mcp_stdio:an_answer_has_a_limit", uncovered = "whether the limit is right, and whether a tool nobody listed has one", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four projects had set a limit where there was none: mcp-go, fastmcp, ai and continue. codex and gemini-cli had a limit and repaired how it measured. fastmcp's second commit is the lost error flag. The size measurement ran on Python 3.14."
+++

The author of a tool tests it on a small file. The model calls it on the largest one there is.

```text
9,000 characters of coloured output  ->  10,000 bytes  ->  22,002 bytes once it is JSON
```

* **Set a limit in the tool itself**, in lines and in bytes. One project settled on 2,000 lines and 50 KB.
  One long line passes a limit on lines alone.
* **Say that it was cut, how much is left and how to get it**: an `offset` and a `limit`, or the path of a
  file that holds the whole.
* **Keep the end as well as the start** of a command's output. The error is often on the last lines.
* **Measure what is sent.** Escape codes, quotes and control characters grow when the text is encoded, so a
  limit on the text is not a limit on the message.
* **Cut the content and keep the rest.** One limiter dropped the error flag, and a failure became a success.
* **Cut at a character**, not in the middle of one.

Failure-mode check: **what does this tool return for the largest file in the repository?**

An API's form of this is `[R:a-list-comes-in-pages]`.
