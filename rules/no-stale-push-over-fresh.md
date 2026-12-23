+++
tag = "R:no-stale-push-over-fresh"
title = "Never push a stale copy over a fresher target"
error_class = "Writing a mirror, template or snapshot onto a live target without establishing which side is authoritative, so an older copy silently replaces newer real content"
home = { kind = "global" }
created = "2026-08-16"
origin = "mined"
status = { kind = "partial", by = "pack-detector:ask-before[force-push] + pack-detector:ask-before[mirror-that-deletes]", uncovered = "whether a plain copy replaces newer content, and which side is authoritative", date = "2026-12-23" }
incident = "claude-workflow, 2026-08-16: `sync-to-system.sh --apply --yes` would have replaced a July global configuration with a May fork, and with it four of the enforcement hooks themselves -- ten files, no prompt, no indication that the source was the older side. The direction was never established anywhere in the script; it simply wrote. Ported into this library 2026-08-25."
published_incident = "A synchronisation script run with its apply and assume-yes flags would have replaced a two-month-newer configuration with an older fork of it — ten files including four of the enforcement hooks themselves, with no prompt and no indication that the source was the older side. The direction of freshness was never established anywhere in the script; it simply wrote. A sync that does not know which side is newer is not a sync, and the flags that make it unattended are exactly the ones that remove the last chance to notice."
+++

```text
Run:     a sync script, with its apply and assume-yes flags
Source:  an older fork of the configuration
Target:  the live configuration, two months newer
Result:  ten files would have been replaced, four enforcement hooks among them;
         no prompt, and no sign that the source was the older side
```

* **Make the script refuse when the target is newer than the source, and say which side is
  behind.** This holds for any script that writes a mirror, template or snapshot onto a live
  target. Direction is the property to check; sameness is not.
* **Check direction in the script; a diff prompt is not a guard.** A diff shows what differs and
  never which side is authoritative. A person clicking through a prompt cannot see modification
  times, provenance, or which copy anyone has been editing. Approving a diff feels like a decision,
  and it supplies none of the information the decision needs.
* **Where a live authority exists, make the template lose unconditionally.** A global
  configuration, a production dataset and a running deployment are live authorities. The force
  flag must not reach this guard. A flag that overrides a directional guard gets used: by the
  person who is most sure and least informed, on the day the guard was right.

Failure-mode check: **if my copy is the stale one, what does this destroy, and would anything tell
me?** Ask it before writing such a push. The characteristic answer is nothing. The operation
succeeds and reports success. Someone finds the loss later, looking for a change they know they
made.

This is the directional sibling of `[R:generate-guards-unversioned]`. That rule guards content that
exists nowhere else; this one guards the newer of two copies that both exist.
