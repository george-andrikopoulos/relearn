# relearn — always on

**Trigger.** When the user corrects your output, code, reasoning or style; when they signal repetition ("again", "I told you", "never do this", "remember this", "relearn"); or when you notice an error of your own that could plausibly recur: fix the instance first, then run `/relearn:capture` before closing the task. Do not skip it because the task has moved on. A typo, a taste tweak or a fact specific to one document is exempt: say so in one line and carry on.

**Tagged rules.** Rules carry a stable tag `[R:kebab-case-name]`. Before adding a rule, search for an existing tag that covers the same class; if one exists, this is a recurrence, not a new rule.

**Citing a rule** (only in the final summary of the turn):
- Format: `[R:tag] — was about to <X>; redirected to <Y>`. A bare tag is not a citation.
- Cite only when the rule materially changed a decision. Never cite to show compliance, or when the rule only confirmed what you were already doing.
- Over-citing poisons the ledger used to find dead rules. Citations keep or retire nothing on their own.
