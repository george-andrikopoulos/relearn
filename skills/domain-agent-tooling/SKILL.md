---
name: domain-agent-tooling
description: "Engineering discipline for working in agent-tooling. Covers: a model turn is for judgment"
---

# domain: agent-tooling rules

## Spend a model turn only where the next step needs judgment [R:a-model-turn-is-for-judgment]

> Written down from Programmatic tool calling, Claude API documentation, https://platform.claude.com/docs/en/agents-and-tools/tool-use/programmatic-tool-calling -- read 2026-10-24, re-read and every cited figure checked 2026-10-25.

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

<!-- relearn:generated v0.1.0 sha256=78f4dcf62e3a0c773173750d1b5f3a1ad369c40e42d75db60ecc72eb94fa791b rules=R:a-model-turn-is-for-judgment -- DO NOT EDIT; regenerate with `relearn build` -->
