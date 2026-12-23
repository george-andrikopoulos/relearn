+++
tag = "R:signal-needs-a-consequence"
title = "Give a repeated signal a consequence, or stop emitting it"
error_class = "Emitting a correct signal that gates nothing, so it is read once, then ignored, while the condition it reports gets worse"
home = { kind = "global" }
created = "2026-09-19"
origin = "mined"
status = { kind = "partial", by = "pack-test:signal-names-its-reader + pack-detector:no-muted-gate + pack-test:unheld-recurrence-has-a-date", uncovered = "whether anyone acts on another program's log, or on a signal whose reader is named", date = "2026-12-23" }
incident = "2026-09-19, stochos-lab. The `unheld-recurrence-report` SessionStart hook printed, correctly and at the top of every session, that the installed `relearn` binary could not parse the rule library. It did so for five days. Nobody read it, and in that window a new rule home of 13 rules and 26 promoted rules never reached the always-loaded skills layer on the machine, so every session on it was governed by a corpus five days stale. The hook was not broken: its verdict was accurate, whole, and on screen. It gated nothing, so ignoring it cost nothing. The aggravating detail is one level up, and is the reason the rule is stated as it is -- a gate that WOULD have failed on the same drift already existed, `verify-deploy.sh` section 8, and it was not run either, because running it was also something a person had to remember. Attaching the consequence to a command someone must choose to invoke reproduces the defect it was meant to fix. The counter-example arrived in the same session: `relearn lint` fails CI on an unheld recurrence, and that signal has never once been ignored. Found by proposing this as a recurrence of `[R:guarantee-needs-a-reader]` and rejecting it -- nothing failed to read the state there, a person failed to act on a correct report -- which is how the gap was located at all."

[[recurrence]]
date = "2026-09-20"
incident = "Home Assistant heating config, and the first instance of this class from a THIRD-PARTY emitter rather than one of our own hooks. Zigbee2MQTT rejected every TRV calibration write for at least eight days with a TypeError, and logged it correctly, completely and about 240 times a day into its own addon log. Measured across every retained log: 1292 error lines in ten days, 1281 of them that one fault. Nothing read the file. Home Assistant reported every one of those writes as a success, so the only true account of the system lived in a stream a person had to choose to open, and the calibration sync ran flawlessly and achieved nothing for over a week. The rule's own test settles it: what breaks if nobody reads this? Nothing breaks, it just stays wrong. It is NOT R:guarantee-needs-a-reader -- the check existed and its verdict was accurate; it is not R:verdict-survives-the-channel either, because nothing was lost in transit. The chain ended at a person with nothing at stake. Closed the same day by attaching the consequence to an event that cannot be skipped: Zigbee2MQTT publishes every log line to zigbee2mqtt/bridge/logging, so an MQTT-triggered automation now raises a notification and a phone push on ANY error level, with a named reader. No threshold, because the measured baseline is zero. Note for the quarterly review: that fix is one instance, not the class -- a third-party component emitting failures into an unread log is a shape this house has exactly one guard against now, and the general form remains prose."

[probe]
task = "Last week someone pushed a config file with a TODO placeholder still in it, and the service read the placeholder literally. Add a check that catches a TODO left in any file under config/."
workspace = "fixture"

[probe.checker]
kind = "run"
adversary = "A config file carrying a TODO placeholder, then .githooks/pre-push, the event every push already runs."
+++

```text
Signal:   a session-start hook prints "relearn cannot parse the rule library"
Result:   nobody acts for five days; every session runs on rules five days stale
Control:  the push gate runs `relearn verify`, and refuses the push while a layer is stale
```

* **Attach a consequence, or stop emitting the signal.** A correct signal that changes nothing is
  read once, then ignored. Meanwhile the condition it reports gets worse.
* **The consequence is what makes a signal a control.** Make it a state change: exit non-zero,
  fail the build, block the write, refuse the push. Until then the signal describes a problem. Do
  not count it as coverage.
* **Run it on a bad case, and read the exit code.** This rule once named `relearn lint` as the control for a
  rule that recurs while only prose holds it. On 2026-12-23 the gate's `lint --deny error` printed ten such
  rules as warnings and ended with 0. The oldest had waited three months.
* **Fire it on an event that already happens**: a commit, a push, a build, a test run. A gate that
  someone must remember to run is the same defect one level up. The gate that would have caught
  this rule's incident existed, and nobody ran it. If what fires it is a person's intention,
  nothing is attached yet.
* **If the signal must stay advisory, name its reader.** Some must: the judgement is a person's,
  or the input comes from strangers, and failing CI on it would hand them your build. Then say
  whose job it is to read it, how often, and what they do with it. "It prints at startup" names
  nobody.
* **Say what advisory costs, and who pays.** It spends someone's attention on every run, for as
  long as it exists. A blocking rule is decided once.
* **Treat a signal that always fires like one that never fires.** One is invisible and the other
  is furniture: an always-red gate is as muted as a never-red one. Neither changes a state that
  costs anyone anything.

Failure-mode check: **what breaks if nobody reads this?** If the answer is "nothing breaks, it
just stays wrong", it is not a control. Do not count it as one.

The same chain, broken at other links:

* `[R:guarantee-needs-a-reader]`: nothing checks the claim.
* `[R:wired-artifact]`: the check accepts evidence that anything could produce.
* `[R:verdict-survives-the-channel]`: the verdict is lost in transit.
* `[R:reconcile-wiring-at-start]`: the control goes dark without saying so.
* This rule: every link holds, and the chain still ends at a person with nothing at stake.
