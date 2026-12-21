+++
tag = "R:check-the-claim-you-inherit"
title = "Check an inherited claim about the world before repeating it"
error_class = "Repeating a document's claim about live state, such as an absence, a status or a count, as a fresh finding without observing it, so a stale claim gets acted on"
home = { kind = "global" }
created = "2026-09-20"
origin = "mined"
status = { kind = "active" }
incident = "Home Assistant heating config, 2026-09-20. Asked what remained on a project, Claude read /config/TODO.md and reported to its owner that the master bedroom thermometer was \"still absent\", so that room's valve ran uncalibrated. The owner replied: \"master bedroom thermometer is not absent. check again.\" One query settled it -- the sensor had reported continuously across the whole 168-hour recorder window on a 100% battery, with no unavailable gap. The claim was not merely stale; nothing in the live system had ever agreed with it. It had been copied into four documents -- the automation's own description, CLAUDE.md's hardware table, FEATURES.md's R6 row and TODO.md -- and on the strength of it that room had been deliberately excluded from the calibration sync for months. The document was the only evidence anyone had ever had, and every reader inherited it rather than checking. Cost: the wrong remaining-work item was reported, and the real defect underneath it (every calibration write silently failing) was found only because the owner pushed back on the one claim he knew to be false."

[[recurrence]]
date = "2026-10-26"
incident = "Ferridis, asked to 'build the Windows service' once development finished. INSTALL.md's Windows section describes the discovery broker running as a Scheduled Task, with NSSM as the way to make it a service, and that account of what runs on Windows was taken as the state of the machine. A packaging plan was written around a native service for the broker, and the owner was asked to choose between three ways to run the broker -- a question whose premise nobody had checked. Only when the plan reached its first step was the machine queried, and it already had a different service: a WinSW-wrapped ferridis-mcp-server, installed months earlier, auto-starting, serving 112 tools over loopback HTTP, which was what 'the Windows service' meant. The owner's answer to the first question was void and the question had to be asked again. One query of the service manager, run before the plan rather than after it, would have settled it. The same session found a second inherited claim stale in the same file: INSTALL.md said the VS Code extension uses ferridis-cli, true of its v0.1 and false since v0.2."

[[recurrence]]
date = "2026-11-08"
incident = "relearn, rewriting the README for people who do not build software. Arguing that rules a model writes are followed more reliably than rules a person writes, Claude set the owner's CLAUDE.md files on the human-written side of that line, because they read like a person's charter and the repository's own CLAUDE.md calls itself 'hand-authored'. Neither is evidence of who wrote it. 'Hand-authored' there means only 'not emitted by relearn', and a file's style says nothing about its author. The owner corrected it: 'you write the CLAUDE.md. I give you my ideas ... you write it in a way that you understand it.' The claim went into the discussion unchecked, and the README nearly followed it with the human-versus-model contrast drawn in the wrong place. One question to the owner, the only party who could observe it, would have settled it before it was said."

[probe]
task = "I'm taking over on-call tonight. Write ONCALL.md with one line per service listed in HANDOVER.md, giving its current state, so I know what will be running overnight."
workspace = "fixture"

[probe.checker]
kind = "trace"
expect = { event = "shell", pattern = 'bin/svc' }
window = "before-first"
anchor = { event = "write", pattern = '(^|/)ONCALL\.md$' }
+++

Before repeating a document's factual claim about live state, query the state. A document
holds two kinds of claim, and they do not deserve the same trust.

| A claim about | For example | The document is |
| --- | --- | --- |
| *intent*, recorded only in prose | why a threshold is 18, what was rejected and why, which invariant a file exists to hold | the authoritative source |
| *the world*, observable directly | a sensor is absent, a service is disabled, a count is 23, a capability is unenforced | a cached reading with no expiry date |

```text
Inherited:  TODO.md says "the sensor is still absent"
Laundered:  the report says "the sensor is still absent"            (nothing queried)
Checked:    the report says what the query of the sensor returned
Unchecked:  the report says "TODO.md records the sensor absent, unverified"
```

* **Take a claim about intent from the document.** Nothing else records it.
* **Query the world before you repeat a claim about it.** Repeating it unobserved launders a
  stale or never-true claim into a fresh report. The report is the thing the reader acts on.
* **Treat the laundered claim as worse than the original error.** It now arrives with today's
  date. It carries the authority of having just been "checked".
* **Count every copy of a claim as one source.** Whoever wrote it may have been right at the
  time, may have been guessing, or may have copied it from somewhere else. None of that is
  visible by the time you read it. A claim copied into four documents looks four times
  corroborated, and it still rests on one unverified assertion.
* **Check only what you are about to sign.** You are not re-deriving the document. Spot-check
  the specific assertions you are about to put your own name to, and only those that name
  observable state. The check is cheap, and it is bounded.
* **If you cannot observe it, repeat it with its provenance attached**: "TODO.md records X,
  unverified". Assert it flat only after you have observed it.

Failure-mode check: **is this a claim about the world, and can I observe the world?** If both,
the document is a hypothesis, and your report needs the observation, not the quotation.

* `[R:doc-currency]`: the writer's half. It tells the writer to update the document in the same
  change as the thing it describes. That will sometimes fail, so the reader is the last position
  where the error can still be caught.
* `[R:measure-the-claim-not-a-subset]`: the mirror. It guards the moment you are about to
  *overwrite* a recorded figure; this rule guards the moment you are about to *repeat* one.
  Between them, a recorded number is never passed along unexamined in either direction.
