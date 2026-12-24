+++
tag = "R:a-tool-call-keeps-its-result"
title = "Cut, compact and resume a history in whole pairs of tool call and result"
error_class = "Shortening, compacting or resuming a conversation at any message, so that a tool call is sent without its result or a result without its call, and the model API refuses every later request"
home = { kind = "domain", name = "agent-tooling" }
created = "2026-12-23"
origin = "codified"
source = "Commits Roo-Code 87317091e; cline 05213f2a7; block/goose 05882bc94; OpenHands 242664f81; langchain 2b6911d9a, 8f7cee0b5; openai-agents-python 443e1f51 -- read 2026-12-23"
status = { kind = "partial", by = "type:agent_types::history::Turn + pack-property:test_every_cut_keeps_whole_pairs + pack-property:test_a_history_that_stopped_anywhere_is_made_whole", uncovered = "whether a history built or cut by other code keeps its pairs", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Six projects had fixed it. The example ran on Python 3.14; no model API was called."
+++

A model API takes a tool call and its result as one unit. Half a pair is an invalid request, and because the
half stays in the history, every request after it fails too.

```python
def cut(history, keep):
    start = max(len(history) - keep, 0)
    while start and "for" in history[start]:      # a result: go back to the message that called
        start -= 1
    return history[start:]
```

* **Move the cut to the edge of a pair.** On a six-message history, keeping the last four began with a
  result whose call was gone. The function above kept five.
* **Count every way a call can end without a result**: the user stopped it, the process died, a limit was
  reached, approval was refused. Write a result that says so, such as "stopped before it finished".
* **Give each call in a message its own answer.** One message can hold several. If one is refused, the
  others still need theirs.
* **Repair at one place, just before sending**, and check the pairs there. Trimming, summarising, branching
  and loading a saved session all pass through it.
* **Test with a history cut at every position**, not at one that happens to work.

Failure-mode check: **for each tool call in the request I am about to send, where is its result?**

A call that was never finished must not be run on resume either: `[R:a-retried-request-acts-once]`.
