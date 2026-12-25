---
name: capture
description: Error-loop discipline that makes a correction permanent instead of letting it die in the session. Use whenever the user corrects a mistake in your output, code, reasoning or style, says you repeated a mistake, or says "relearn", "remember this", "never do this again", "add this to the rules" or "I told you before"; also when you notice an error of your own that could recur. Generalises the instance to its error class, decides whether the answer is a new rule or a repair to an existing control, and proposes a durable home with a named enforcing artefact and the command that runs it.
argument-hint: "[short description of the correction]"
triggers: ["user", "model"]
---

# Relearn — corrections become permanent infrastructure

When an expert corrects an agent's error, the correction normally dies with the session, and the same class of error recurs next month or in the next repo. This loop closes it: every meaningful correction ends with a durable, versioned control living somewhere that is actually loaded next time. One incident retires an error *class*, not an error.

Founding example: an agent recommended io_uring for file I/O near isolated CPU cores because it is "async and low-latency": reputation, not analysis. Without FMODE_NOWAIT support, submissions silently fall back to io-wq kernel workers that land on the very cores the choice was meant to protect. The lasting fix was a standing rule: *never select a mechanism by reputation; state what memory, locks and cores it actually touches; then ask "under what configuration does this cause the exact harm it was chosen to prevent?"* Every relearn should aim for that shape.

## The loop

Run these six steps in order.

### 1. Fix the instance first

Correct the actual error before any meta-work. Never let the loop delay or crowd out the fix.

### 2. Name the error class

Climb one or two levels of abstraction from the instance until the rule would prevent errors beyond this one, then stop. Too abstract is a platitude ("be careful"); too concrete only bans yesterday's bug.

Test: name at least two *different* plausible future errors the rule would prevent. If you can only restate the incident, you have not found the class.

If the correction is genuinely one-off (a typo, a taste tweak, a fact specific to this document), say so and stop. A rules library full of non-generalising entries stops being read.

### 3. Decide whether this is a rule at all

A new rule is the wrong answer more often than it looks, because adding one is always the path of least resistance. Decide which case this is and **state it out loud**:

- **Missing rule.** No control covers this class. Draft one (step 4).
- **Broken control.** A rule, check, type or gate already covers this class and did not fire. Do not add a second rule beside it: that makes the library worse and the failure no less likely. Find out why the existing control failed and repair *that*. A control that exists and does not fire is worse than none, because it is credited and trusted. **Record the second occurrence on the rule that failed**, where the corpus supports it: a `[[recurrence]]` table with its own date and its own incident. Never edit the original `incident` to mention it; that destroys the record of what the rule was written *for*. Recurrence is the only number that says whether a rule is working, so a broken control that goes unrecorded reads afterwards like one that never broke.
- **Structural defect.** The fix belongs in a tool, schema, type or pipeline, not in instruction text. Say so plainly and do not launder it into prose; a rule that compensates for a design flaw is a permanent tax on every reader.

If it is a broken control or a structural defect, the deliverable is a defect report or a design note (or a PR that repairs the control, with the recurrence recorded), not a new rule, and the loop ends there.

### 4. Draft the rule

- Imperative voice, addressed to the future agent.
- One or two sentences of *why*.
- Where the error came from an unverified assumption, build in a check, not just a prohibition.
- Append the incident as a one-line example.
- **Confidentiality.** Incidents must not contain client names, trade or market data, account identifiers, production hostnames, credentials or quotations of internal communications. Describe the error class and what it cost. Where the rule may leave the team, write a separate authored `published_incident`; never derive it by editing the raw incident.
- Short enough to live in a standing instruction file without bloating it.

### 5. Name the home, the enforcing artefact and the invocation

Three things. A rule with a home but no artefact is a wish; a rule with an artefact but no invocation is a wish with a good alibi.

**The home.** Search for an existing related rule first. If one exists and the error still happened, the rule failed and step 3 applies: strengthen it, never add a duplicate beside it.

**Where the team has a rule corpus** (a git repository with one file per rule in `rules/`, compiled by `relearn build`), the rule goes there and nowhere else. A `SKILL.md`, an `AGENTS.md` and a `.devin/rules/` file are then *emitted targets, not homes*: a rule written straight into one forks it from its source, and nothing records the divergence. Choose the home; the targets follow from it.

| The correction concerns… | Home in the corpus |
|---|---|
| Any project, any language | `global` |
| A language, a runtime, or a performance regime | `domain=<name>`: `rust`, `java`, `low-latency` |
| One specific project or repo | `project=<path>` |
| A control framework an employer imposes | `org=<name>`: withheld from federation |
| A preference or a fact about one engineer | Not a rule: a personal-scope note, proposed through Devin's approval card |

**One home, and `applies_to` is not a second one.** Home says *who owns and maintains this rule* and has exactly one answer. `applies_to` says *who should load it* and may have several, so a low-latency rule that Rust and Java engineers both need is one file with one tag, compiled into both builds. A scope is an **audience** (`rust`, `embedded`), never a topic (`performance`); the topic is what `error_class` carries.

**Where there is no corpus**, the rule goes into a file that Devin loads. Say in the same breath that it is a copy with no source.

| The correction concerns… | File in Devin |
|---|---|
| A domain an existing skill covers | That skill's `SKILL.md` (in its repo under `.agents/skills/<name>/`). Propose the exact edit. |
| A recurring domain with no skill yet | A new small skill at `.agents/skills/<name>/SKILL.md` in the repo it governs, or in the shared rules repo if it spans repos |
| One repo's conventions | That repo's `AGENTS.md`, or `.devin/rules/<tag>.md` with `trigger:` frontmatter (`always_on`, `model_decision` + `description`, `glob`, `manual`) |

Do not use Devin Knowledge items for new rules; Devin directs new instructions to skills.

**Always-loaded vs configuration-dependent.** A rule committed to a repo reaches every session and every engineer working in that repo. A personal-scope rule applies only to one person's sessions: say so in the same breath and record it as *exposed*, not *enforced*. Pick the narrowest trigger that still fires: `always_on` costs context in every session; `model_decision` depends on the description being specific.

**Enforcing artefact and invocation.** Name the command, its arguments and the pipeline stage that runs it, and confirm that is the command CI actually runs. A real artefact whose default invocation has been failing for months is a control that reports success while doing nothing. Devin hooks are best effort and fail open: never record a hook as the enforcing artefact for anything critical; prefer a type, a test or a CI gate.

**Delivery.** Devin sessions cannot edit an installed plugin or another scope's files in place. Deliver the change as a branch and PR against the home (the corpus, the repo, or this plugin's source repo), or as an exact snippet with where to paste it. Never drop a change because the file cannot be edited in place.

### 6. Version, tag and record

Give every rule a stable tag `[R:kebab-case-name]`. It is the rule's identity everywhere: the corpus filename, the ledger row and the citation.

**Where a corpus exists, author with the tool, not by hand.** `relearn new` writes the front matter and refuses to overwrite anything, the same tag included:

```
relearn new --tag R:x --title "..." --error-class "..." --home domain=low-latency \
            --on 2026-09-19 --incident-file inc.md --body-file body.md [--dry-run]
```

It writes the mechanical part and nothing else. **The body and the incident are the rule.**

**Provenance is mandatory, and `origin` is part of it.** A rule with no date, no triggering incident and no error class does not parse. State the origin honestly; the three are not interchangeable:

- `mined`: something actually went wrong, with a dated failure behind it. The default, and the only one that counts as evidence.
- `codified`: standing practice written down, with no single incident to point at. It may name the artefact it was written down from (`source`), and should when that artefact is someone else's. Never label doctrine as experience.
- `mandated`: a control framework requires it, and it carries its approval. It is held out of the recurrence statistics: it was never mined, so it is not evidence, and it is not *inert* either.

**`status` has four values:** `active` (prose alone holds the rule), `partial` (controls cover part of the class, and it must name what they do **not** cover), `graduated` (a named control claims the whole class) and `attic` (withdrawn, with a reason and a date). Do not claim `graduated` for ground the control does not cover: `partial` is the honest one.

**The ledger.** Then add the row to the team's rules ledger: tag, date, origin, incident, home, layer, enforcing artefact, invocation. `rules/` is where a rule is *recorded*, the ledger is where recurrences are *noticed*, and the quarterly review reads the ledger. It must live in git, in the team's rules repository, because a cloud session's home directory does not persist: a row written anywhere else is lost when the session ends.

**Where there is no corpus,** do the same work by hand and say so: date the rule, write its tag into its text, and append one changelog line (date, error class, trigger incident). The provenance is then a convention rather than a parse error.

## Citation protocol: why the format is strict

The always-on rule gives the format: `[R:tag] — was about to <X>; redirected to <Y>`. The ledger exists to find **dead** rules, not to reward live ones. Performative citations poison the dataset the quarterly review depends on; a poisoned ledger is worse than none because it lends false confidence to pruning. An applied-but-uncited rule is normal: deeply absorbed rules stop feeling like deflections, and that is success.

No rule is kept, retired or ranked on citation count. Survival is decided by the review table: recurrence → strengthen; hot surface → keep; checkable → graduate to a check; cold surface → challenge-test before retiring. There is nothing to game.

Any metric or check you write during this loop falls under the plugin's triggered rule `self-checks` and the class it guards, `[R:evidence-must-discriminate]`.

## Output

End every relearn with this block so the user can approve at a glance:

```
RELEARN
Instance:    <the specific error, one line>
Class:       <the generalised failure mode, one line>
Kind:        <missing rule | broken control | structural defect>
Rule:        <drafted rule text with [R:tag], or "n/a, see defect report">
Home:        <global | domain=<name> | project=<path> | org=<name>, or the file where there is no corpus; + why, and always-loaded or configuration-dependent>
Origin:      <mined | codified (+ source) | mandated (+ approval)>
Recurrence:  <n/a, new rule | recorded on [R:tag], now <n> occurrence(s)>
Enforced by: <artefact + exact invocation | "partial: covers X, not Y" | "NOTHING YET: exposed">
Action:      <PR opened / snippet to paste / new skill scaffolded / personal rule proposed / defect filed>
```

Then carry out the action the user approves.

## Judgement notes

- Severity gates effort: a subtle error that cost real debugging time gets the full loop; a cosmetic slip gets one sentence and maybe no rule.
- If the user is frustrated ("I told you this before"), look for an existing rule before drafting a new one. A failed existing rule is the more important finding; say so.
- Repetition markers ("again", "I keep telling you") are strong triggers even without the word relearn.
- When unsure whether a correction generalises, draft the class and rule anyway and let the user reject it. Proposing costs a paragraph; a dropped correction costs the error forever.
- When the correction is about the team's own practice, tooling or process, read the artefact that defines it (the skill, the repo, the pipeline config) before writing anything. Domain convention describes the genre, not this instance.

> Revision 2026-07-20: rule tagging and the counterfactual-required citation protocol.
> Revision 2026-08-20: step 3 fork, invocation requirement, loaded vs configuration-dependent homes, checks that validate your own rules.
> Revision 2026-12-15: ported to a Devin plugin. Homes remapped to repo skills, `AGENTS.md`, `.devin/rules/` and personal scope; ledger moved into git because cloud-session home directories do not persist; hooks excluded as enforcement because they fail open; confidentiality line added to step 4; checks section moved to a triggered rule that cites `[R:evidence-must-discriminate]` rather than minting a second tag for its class.
> Revision 2026-12-25: brought in line with the skill's 2026-09-19 text. Three kinds, a recurrence being recorded on the rule that failed; the corpus homes and `applies_to`, Devin's files being homes only where there is no corpus; `relearn new`, three origins with `source`, and `status`; the Origin and Recurrence lines of the block.
