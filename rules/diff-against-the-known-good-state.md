+++
tag = "R:diff-against-the-known-good-state"
title = "When something used to work, test what changed since then first"
error_class = "Diagnosing a regression by tuning parts that have not changed since it last worked, so the real difference goes untested and each half-helping tweak lengthens the search"
home = { kind = "global" }
created = "2026-10-13"
origin = "mined"
status = { kind = "active" }
incident = "Home Assistant heating, 2026-10-11 to 2026-10-13. The combi short-cycled (~23 starts/h of ~22 s burns). Its owner said early on that under the previous control (an Ideal Halo thermostat, no TRVs) it never short-cycled. Over two days Claude tuned the side that had not been shown to differ: raised the minimum flow temperature, set a 30 % modulation cap, attempted a 60 °C trial, switched the controller to a new anti-cycling algorithm, and ruled out pressure and the bypass. The owner then pointed at the valves. Setting all six TRVs fully open — recreating the known-good state — produced one continuous 21-minute burn at minimum modulation within 20 minutes of trying. The difference between the working and the broken configuration had been named on day one and was the last thing tested."
+++

When something used to work, find what changed since then and test that first. A regression has a
known-good state behind it. That state is the most valuable fact in the diagnosis.

```text
Symptom:    the boiler short-cycles; under the old thermostat, with no valves, it never did
Tuned:      flow temperature, modulation cap, control algorithm, over two days
Diff test:  all valves fully open, recreating the no-valve setup; one continuous burn within 20 minutes
```

* **Write down the differences before adjusting anything**: hardware, settings, versions,
  controllers, people, weather. Everything that did not change since the known-good state is, for
  this symptom, already exonerated.
* **Rank the differences by how cheaply each can be neutralised.**
* **Recreate the known-good state for one difference at a time, cheapest first.** Revert it,
  bypass it, or force it to the old behaviour. One such experiment can retire a whole family of
  theories that tuning would only ever nibble at.
* **Test the differences, not the parts that stayed the same.** Tuning what did not change spends
  effort where the evidence says the fault is not. Each plausible tweak that half-helps makes the
  search longer, because it looks like progress.
* **Treat a known-good state the owner volunteers as the starting map**, not as background: "it
  worked with the old thermostat", "it was fine before the upgrade".

Failure-mode check: **what is different from when it worked, and have I tested neutralising that
difference?** If the honest answer is "I have been adjusting things that were the same then", stop
and run the diff experiment first.
