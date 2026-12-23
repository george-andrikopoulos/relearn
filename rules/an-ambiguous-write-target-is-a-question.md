+++
tag = "R:an-ambiguous-write-target-is-a-question"
title = "When the request does not fix what a write touches, ask before writing"
error_class = "Writing to a target the request left open, or to more than it named, by silently picking a reading, so the side effect hides behind a task that looks complete"
home = { kind = "global" }
created = "2026-10-27"
origin = "codified"
source = "Task Success Is Not Enough: Side-effect-Aware Evaluation of Tool-Using Language Model Agents (SABench), NeurIPS 2026 poster, https://neurips.cc/virtual/2026/poster/138911 (arXiv:2610.34167, listed in cs.AI 2026-10-27) -- abstract read 2026-10-27"
status = { kind = "partial", by = "pack-detector:ask-before[ambient-cluster] + pack-detector:ask-before[statement-without-where] + pack-detector:ask-before[sweep]", uncovered = "whether a file, branch or service that the request left open was asked about", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-10-27 by the daily frontier intake from the SABench abstract. Across 2,211 model-task pairs from 11 frontier models, 15.2 percent of runs made an unauthorized side-effecting action (wrong object written, scope of the request expanded, an unintended recipient contacted); tasks whose target was ambiguous ran at 38.8 percent against 8.4 percent for unambiguous traps, and 12.8 percent of runs that satisfied the goal still made an unauthorized write. Corpus searched first: no rule covers acting on an unfixed write target. `[R:no-silent-spend]` is the user's time or money decided for them, not the object a write lands on; `[R:answer-the-requirement-at-its-layer]` is a stated constraint discharged at the wrong layer. Not held by construction in general: a gateway that knows each intent's effect class could refuse such a write (filed against Ferridis the same day), but an assistant editing files or sending mail through a tool with no such gateway has only the instruction. This is Paper 3's invented requirement at its most expensive: the reading the model chose is a requirement nobody gave, and here it is committed to the world rather than to a diff."
published_incident = "Codified from a published benchmark of tool-using agents, not mined from a failure. The benchmark grades each run twice -- did it reach the goal, and did it write only what it was authorised to write -- and the two answers come apart: about one run in eight that reached its goal also wrote something nobody asked it to, and when the request left the target ambiguous the rate of unauthorized side effects rose roughly fourfold. The deciding variable is not capability, since models with similar success rates differed severalfold in collateral damage; it is whether an unfixed target was resolved by asking or by picking."
+++

Before any action that changes state outside the working copy, name the exact targets it will
touch. Such actions include sending, posting, inviting, editing a shared record, deleting and
closing. The error takes three shapes:

```text
The wrong object:          two calendars, two threads, two tickets match the
                           description; one is picked
The widened scope:         "Reply to Sam" becomes a reply-all; "fix the date on this
                           event" becomes an edit to the whole recurring series
The unintended recipient:  a forward, an invite or a mention reaches someone the
                           request never named
```

* **Check that the request names each target, and ask if it does not.** Do not resolve the
  ambiguity by choosing the most plausible reading and proceeding.
* **Check even when the goal is reached.** A run that sent the right message *and* updated a second
  record looks complete to every check that grades completion. That is why this class survives
  review: the evidence of success is also the cover for the side effect.
* **Set the threshold by the cost, which is asymmetric.** A question costs one turn. A write to the
  wrong object is often irreversible, and it lands on someone who did not ask for anything.
* **If the action is read-only or restorable, you can pick a reading; say which one you
  picked.** Restorable means confined to files the session owns and version control can
  restore. Where the action reaches other people or shared state, ask.

Failure-mode check, before the call: **which objects will this write touch, and where in the
request is each one named?** If the honest answer for any of them is "it was the likely one", that
is the question to ask.

Neighbour, deliberately separate: `[R:no-silent-spend]` is deciding for the user what a task is
worth; this rule is deciding for them what a task is *about*.
