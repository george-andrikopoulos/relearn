+++
tag = "R:a-tool-name-is-short-and-unique"
title = "Make a tool's name fit the API's limit without losing what tells it apart"
error_class = "Joining a server's name and a tool's name and cutting the result at the limit, so the API refuses the name or two tools become one"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits gemini-cli fe049c286; cline 5a9c637e3; pydantic-ai 475e6c171; github-mcp-server b5e3348; openai-agents-python 9f4292e5; codex 1e489adad0 -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::name::Names + pack-property:test_two_tools_never_share_a_name + pack-test:mcp_stdio:names_fit", uncovered = "whether names stay unique behind a prefix that another client adds", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Six projects had fixed it. An earlier form of the example gave `a__b` with `c` and `a` with `b__c` the same name; this one gave 3,844 pairs made of `a` and `_` 3,844 names. The example ran on Python 3.14."
+++

The author of a server does not know which prefix a client puts in front of the name. The client does not
know how long the names are.

```python
def short(server, tool, limit=64):
    full = f"{server}__{tool}"
    safe = re.sub(r"[^A-Za-z0-9_-]", "_", full)
    if safe == full and len(full) <= limit and full.split("__") == [server, tool]:
        return full                              # no other pair gives this text
    pair = json.dumps([server, tool])
    return f"{safe[:limit - 9]}_{hashlib.sha256(pair.encode()).hexdigest()[:8]}"
```

The two long names below came out different, with 64 characters. Joined without the `split` test, `a__b` with
`c` and `a` with `b__c` were one name (`[R:a-key-marks-where-each-part-ends]`).

* **When a name must be changed, add a short hash of the whole name.** Two names of 75 and 74 letters became
  one when cut at 64. `a.b` and `a_b` became one when the dot was replaced.
* **Keep a map from the short name to the server and the tool.** Never split the short name to find them.
* **Make the result the same every time**, since saved conversations contain it.
* **Know the limit of each API you send to.** One client used 64 characters for one provider and 128 for
  another.
* **In a server, choose short names**, and leave the server's own name out of them.
* **If two names are still equal, report it.** Do not let the later one replace the first in silence.

Failure-mode check: **which two of my tools have the same first 64 characters once the prefix is on?**

A database cuts names the same way: `[R:a-long-name-is-cut-without-an-error]`.
