---
trigger: model_decision
description: Apply when writing or trusting a metric, script, test or check that is meant to confirm a hypothesis, validate a rule, or prove that a fix or control works.
---

# Checks you write to validate your own rules

This is a section of the relearn loop, not a rule of its own: the class it guards is `[R:evidence-must-discriminate]` (name the rival hypothesis before calling one confirmed). It is a triggered rule here so that it loads whenever a check is being written, not only during a relearn.

A check built to confirm a hypothesis, by the party holding the hypothesis, fails toward confirmation. This is the default behaviour, not carelessness, so design against it.

Before trusting any metric, script or check you wrote:

1. **Ask what else can produce the signal it accepts.** A check that pattern-matches on a date, a header, a changed line or the presence of a file is not verification, because many things produce those. It must consume something only the success path can produce.
2. **Hand-sample the raw matches before reporting the number.** Not the summary, the matches. Example: a metric counting every changed line in a task list reported a 94.7% deferral rate; it scored completed items being ticked off the same as new items being parked, and was wrong by a factor of eighteen. Reading twenty raw matches caught it; nothing in the metric did.
3. **Write down the threshold that would falsify the claim before running the check**, and commit it somewhere with a real timestamp (a git commit, not a hash pasted into a chat).
