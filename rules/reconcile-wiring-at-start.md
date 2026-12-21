+++
tag = "R:reconcile-wiring-at-start"
title = "Reconcile declared against active wiring on a schedule the guard cannot break"
error_class = "Trusting a declared control without checking it is active, so a commented-out, moved, unexecutable or overwritten guard goes dark unannounced until something happens to notice"
home = { kind = "global" }
created = "2026-08-16"
origin = "mined"
status = { kind = "partial", by = "hook:session-wiring-check", uncovered = "the drill that proves the alarm fires, and any machine but the one the hook runs on", date = "2026-11-02" }
incident = "2026-08-16: all nine PreToolUse hooks went unwired when settings.json was rewritten by an unidentified writer. Nothing announced it. It surfaced about eighty minutes later, and only because an unrelated audit happened to run the deploy verifier -- edits that should have been blocked went through in the interval. The file was tracked, which is why the entry condition had to be declared-not-equal-to-active rather than 'the wiring is unversioned': scoped to unversioned files, this rule would have excluded the very case that produced it. Ported into this library 2026-08-25."
published_incident = "Nine write-time hooks went unwired when their settings file was rewritten by an unidentified writer. Nothing announced it. It surfaced roughly eighty minutes later, and only because an unrelated audit happened to run a deployment verifier — edits that should have been blocked went through in the interval. The file was tracked in version control, which is why the condition had to be stated as declared-wiring-differs-from-active rather than as a check on unversioned files: scoped that way, the rule would have excluded the very case that produced it."
+++

The entry condition is **declared is not active**. It is not "the wiring is unversioned". A
tracked control goes dark just as quietly as an untracked one: a commented-out entry, a moved
path, a lost executable bit.

```text
Declared:  nine write-time hooks, in a settings file tracked in version control
Active:    none; an unidentified writer rewrote the file, and nothing announced it
Noticed:   about eighty minutes later, when an unrelated audit ran a deployment verifier
Meantime:  edits the hooks were there to block went through
```

* **Do not rely on version control to notice.** It yields a diff, but a diff does not tell you
  a guard is inert now. Nobody diffs a file they have no reason to suspect.
* **Treat unversioned as an aggravating factor, never the qualifier.** It removes the diff, the
  revert and the attribution. Scoped to unversioned files, this rule would have excluded the
  case above.
* **Check declared against active on a schedule that does not depend on the guard being
  alive.** A check that dies with the guard reports nothing.
* **Report by name which control is inert.** A count is not actionable and reads as noise. A
  name is a work item.
* **Prove the alarm in the dark state.** An alarm never observed firing is not known to fire.
  Exercise it against a deliberately broken configuration: delete the hook block in a temporary
  home directory, and confirm the check names each drifted control.
* **Run the drill, or the regress moves up a level.** Without it, the reconciliation becomes an
  unverified control one level up. The drill is what ends the regress.

Failure-mode check: **if this control switched itself off, what would tell me, and when?** If
the honest answer is "the next audit", the control is off for as long as audits are apart. That
interval is the real guarantee, not the control.

The drill is `[R:wired-artifact]` applied to the thing doing the watching.
