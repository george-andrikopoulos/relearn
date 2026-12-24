+++
tag = "R:a-tool-call-with-broken-arguments-does-not-run"
title = "Refuse a tool call whose arguments did not arrive whole"
error_class = "Turning arguments that are missing, cut off or not valid JSON into an empty object or a repaired one, so the tool runs with values the model did not choose"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits opencode c9e1ed7080; openai-agents-python 1b7eb28f; pydantic-ai 1bd2afbfd; crewAI c4a328c9d; cline 3532987ce; and for the call that has no arguments, continue 278a2095f and litellm 73136d9070 -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::args::Whole + pack-detector:arguments-made-up + pack-test:mcp_stdio:broken_arguments_do_not_run", uncovered = "whether a default hides an argument that the model did not send", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed it: opencode, openai-agents-python and crewAI. In pydantic-ai and cline no tool had run: the whole turn had failed, and now the model is told. Two others had fixed the opposite: a call with no parameters that was refused for being empty. The parse ran on Python 3.14; the repair is described, not run."
+++

Arguments arrive as streamed text, and the stream can stop in the middle. A default filled in there is a
decision that nobody made.

```python
raw = '{"path": "/srv/app", "recurs'         # the token limit cut it off
json.loads(raw)                              # Unterminated string: stop here
# a "repair" gives {"path": "/srv/app"}, which runs without the rest
```

* **Run the tool only if the text parses and passes the schema.** Do the check for an empty object too: one
  project skipped validation when there were no arguments.
* **Do not repair.** A partial parser is for showing progress on the screen.
* **Read why the model stopped.** If the token limit ended the answer, the last call may be incomplete.
  Raise the limit or say so. The same request again ends at the same place.
* **Return the parse error to the model** as that call's result.
* **Accept an empty text only for a tool with no required parameters**, and there read it as `{}`.
* **Let an approval rule that cannot read the arguments ask the user.** It must not approve.

Failure-mode check: **if the stream stops at the worst character, what does this tool do?**

The result that the refused call still needs is `[R:a-tool-call-keeps-its-result]`.
