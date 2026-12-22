+++
tag = "R:a-model-turn-is-for-judgment"
title = "Spend a model turn only where the next step needs judgment"
error_class = "Spending a model turn on a step that only reads a field, or scripting a step that needs judgment, so the chain costs more or parses blindly"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-10-25"
origin = "codified"
source = "Programmatic tool calling, Claude API documentation, https://platform.claude.com/docs/en/agents-and-tools/tool-use/programmatic-tool-calling -- read 2026-10-24, re-read and every cited figure checked 2026-10-25"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-10-25 from Anthropic's documentation of programmatic tool calling, read 2026-10-24 and re-read the next day with every cited figure checked against the page. The page's own guidance is two-directional, which is what made it a rule rather than a feature note: fan-out and filterable multi-call chains are a strong fit, and \"strictly sequential workflows where each call depends on Claude reasoning over the previous result\" are named a weak fit, with the vendor's own benchmark showing them costing about 8 percent more for no change in score. The codification pass weighed three candidate classes from that page and kept one. Treating `allowed_callers` as access control -- the page says it \"is not a hard API-level block on direct calls\" -- is already `[R:anchor-outside-the-checked-partys-reach]` in its degenerate form, where the party constrained is also the party doing the checking; that rule is mined, so a `source` note is unconstructible on it, and nothing was added. Leaving a tool's output format undescribed is held by a type in the consuming project -- render the description's output schema from the result type, so the documented and the returned shape have one home -- and was dropped. The independent half of the third candidate is `[R:delegate-a-fan-out]`; what survived is the dependent half, which no existing rule reaches."
published_incident = "Codified from a vendor's published documentation for letting a model call tools from inside a script rather than one turn at a time, not mined from a failure. What made it a rule rather than a feature note is that the documentation argues both directions with its own measurements: a multi-tool workload spent over a third fewer input tokens with no loss of accuracy, while a workload of one or two strictly sequential calls per turn cost more for no change in score. The deciding variable in both is the same, and it is not the mechanism: it is whether each next call needs a judgement about the previous result or only a value read out of it."
+++

For every edge in a chain of tool calls, ask what the next call reads from the previous result: **a
field, or a conclusion?** A model turn is worth its round trip only when the answer is a conclusion.

* **Put a stretch that only reads fields in one script**, and return to the model only what it has to
  judge. An id out of the last response, a row count, a status or a filter over a list is mechanical,
  and code can follow it. Through the model, each call pays a full sampling round trip and puts the
  whole intermediate result in context. "Each call needs the last result" sounds like a reason to stop
  and think; usually it is only a reason to read a key.
* **Keep the model turn where the next step needs a conclusion**: whether a result looks wrong, which
  of three readings of an ambiguous record is meant, whether to stop. A script does not remove that
  judgment. It hands it to whatever the script hard-coded, and adds container and script overhead.
* **Check, inside the script, every field that can carry an error**, and hand back what it found. A
  result that stays in a script never enters context, so the model never sees an error string, a
  partial page or an anomalous value. If the script cannot check it, that edge needs the model.
* **Measure billed tokens with and without, on representative traffic, before enabling it
  everywhere.** Neither direction is the default. In the vendor's own figures, scripting a workload of
  one or two strictly sequential calls per turn left scores unchanged and cost more, while on a broad
  multi-tool workload it cut billed input tokens by over a third.

Failure-mode check: **for each edge, what does the next call take from the last result?** If it is a
value at a known path, the round trip bought nothing. If it is a decision, the script cannot make it.
If you cannot say which, you do not yet know the chain well enough to choose.

The independent case, the same lookup over an already enumerated list, is `[R:delegate-a-fan-out]`:
once the list exists, walking it one model turn at a time buys nothing. This rule is the dependent case.
How to decide the trade is `[R:measure-cost-per-task]`.
