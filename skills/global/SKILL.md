---
name: global
description: "Engineering discipline that applies to every project and language. Covers: guarantee needs a reader; verdict survives the channel; check the claim you inherit; verify through production path; no silent spend; prefer by construction; detector excludes own definitions; doc currency; measure the claim not a subset; repair the lying artefact; signal needs a consequence; add only what was asked; anchor outside the checked partys reach; delegate a fan out; diff against the known good state; evidence must discriminate; measure cost per task; one home per rule; search before you build; source practice from its artefact; a wait is capped before it grows; an ambiguous write target is a question; case collision; make illegal states unrepresentable; money is not a float; no sentinel values; no stale push over fresh; no weak model for judgment; pin eol for executable text; price every dependency; reconcile wiring at start; review against contract not plan; revision integrity; wired artifact"
---

# global rules

## Cap a timeout or a backoff before the arithmetic that can overflow it [R:a-wait-is-capped-before-it-grows]

> Partly held by type:house_types::Backoff + lint:clippy::arithmetic_side_effects + lint:clippy::disallowed_methods[std::thread::sleep] where the controls pack is installed; whether a timer that takes a plain duration was given a capped one is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nomad f00bff09f; consul 9a9040082; grpc-go cfb96008; prometheus ba860bfd0; go-redis 94f0b7c; tokio 5d5ca118, 13d4800f, 483e4b9e; reqwest ea3d9ca; tonic 6e7619e; rust-libp2p 2d8497b2, c1127039; hickory-dns 90c71b40; hyper dcdd6d10; tikv a3860711c -- read 2026-12-23.

The limit looks as if it protects you, and it is tested one step too late. The bug appears only after
many failures in a row, which is when a tight loop does the most harm.

| 100 ms, doubled | 36 times | 37 times | 64 times |
|---|---|---|---|
| Go, `base << n` | 1 908 874 hours | **-1 306 346 hours** | **0** |

```go
func wait(attempt uint) time.Duration {
	d := min(base, maxWait)
	for range attempt {
		if d > maxWait/2 { return maxWait }   // the test comes before the growth
		d *= 2
	}
	return d
}
```

```rust
(0..attempt.min(127)).fold(base.min(MAX_WAIT), |d, _| d.saturating_mul(2).min(MAX_WAIT))
```

* **Test the limit before each step, or use arithmetic that stops at the top.** Then stop counting attempts
  as well. A test after the doubling is too late when "no limit" is written as the largest number: the first
  version of the example above then waited -1 306 346 hours at attempt 37, and a property test found it.
* **`base.saturating_mul(2u32.saturating_pow(n))` stops too early.** The factor ends near 2^32, so a base of
  1 ns never waited longer than 4.3 s under a limit of 30 s.
* **Refuse a base of zero.** It never grows, and the Go loop then makes every one of its `attempt` turns.
* **Refuse a duration from outside before you convert it**: a TTL, a header, a query value. In Go,
  `time.Duration(seconds) * time.Second` wraps without a word.
* **A float needs a test that NaN fails.** `NaN < 0` and `NaN > max` are both false. In Rust use
  `Duration::try_from_secs_f64`; the plain form panics.
* **Rust panics on `Instant + Duration`, `SystemTime + Duration` and `Duration` multiplication.** fd did for a
  date on its command line (5becb9d), and wasmtime for a setting (bce00ac86). Use `checked_add` and
  `saturating_mul`. "For ever" is `None`, not `Duration::MAX`.
* **Subtract times so that zero is the floor**: `saturating_duration_since`. A clock can go backwards.
* **Test attempts 0, 1, 40, 64 and the largest integer**, each with a small limit and with the largest one.
  The law to check is `min(first * 2^n, limit)`, computed with big numbers.

Failure-mode check: **what does this wait at the thousandth attempt, and what does a peer have to send to
make it zero?**

The general Go case is `[R:an-integer-conversion-wraps-silently]`. Saying "no limit" with a type and not a
large number is `[R:no-sentinel-values]`.

## Add only what the request or a loaded rule requires [R:add-only-what-was-asked]

> Written down from Don't Over-Engineer It: AI Coding Agents Write Too Much Code, and a Short Prompt Reduces It, arXiv:2612.04613 (v1 2026-12-02), https://arxiv.org/abs/2612.04613 -- abstract read 2026-12-07.

Before writing, name the change the request needs. Then make that change, and nothing a reader
would have to ask you about.

```text
Patch size:   the median ran from under the reference fix to 8 times it, across 14 agents
Oversized:    oversized patches resolved fewer tasks
One prompt:   a short instruction to make the minimal change cut the excess by two fifths
Solve rate:   not lowered; most of the cut came from files the reference never touched
```

* **Leave out what only looks like care.** Think of a refactor next to the fix, a new guard or
  error handling, a docstring, a type annotation, a `--help`, or a reworded README. Think too of
  an edit to a file the request never touched. Each is a decision taken for the user, on no
  evidence that they wanted it.
* **Count the cost in decisions, not lines.** The reviewer now has two changes to read, one
  asked for and one volunteered. The volunteered one ships without anyone deciding it. The diff
  grows by a ratio, not by what the task needed.
* **Do not expect the extra work to buy correctness.** Measured against reference fixes,
  oversized patches resolved fewer tasks.
* **Treat what a loaded rule requires as asked for.** Where
  `[R:definition-of-done-every-change]` is in force, the enforcing test, the ledger row and the
  TODO entry are part of the change, not additions to it. This rule removes what nobody
  required, not what a standing rule requires. Where no rule requires a test, a test is an
  addition like any other.
* **Report what you noticed; do not edit it.** A second defect, a stale comment, a function that
  wants splitting: say it in one line at the end of the reply. Or park it in the project's
  open-work file, if the project keeps one. The user decides whether it becomes a change.

Failure-mode check: **for every file and hunk in the diff, which sentence in the request or a
rule required it?** A hunk with no sentence behind it comes out of the diff. It goes into the
reply as a suggestion.

* `[R:no-silent-spend]`: the session's resources, meaning time, money and attention spent on
  thoroughness without offering the fork. This rule is the artefact's scope: what the diff
  contains. A volunteered hunk can cost no extra time and still break this rule, because the
  owner holds a change they never decided.
* `[R:an-ambiguous-write-target-is-a-question]`: a write against a target the request left
  open. Here the target was plain, and more was written beside it.

## When the request does not fix what a write touches, ask before writing [R:an-ambiguous-write-target-is-a-question]

> Partly held by pack-detector:ask-before[ambient-cluster] + pack-detector:ask-before[statement-without-where] + pack-detector:ask-before[sweep] where the controls pack is installed; whether a file, branch or service that the request left open was asked about is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Task Success Is Not Enough: Side-effect-Aware Evaluation of Tool-Using Language Model Agents (SABench), NeurIPS 2026 poster, https://neurips.cc/virtual/2026/poster/138911 (arXiv:2610.34167, listed in cs.AI 2026-10-27) -- abstract read 2026-10-27.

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

## Keep a check's trust anchor out of reach of the party it checks [R:anchor-outside-the-checked-partys-reach]

Every check that protects something against a party compares that party's input with an
anchor: a public key, an allow-list, a permission, a policy, a hash-chain head. The check is
only as strong as the anchor's position. If the checked party can write the anchor, the check
verifies the adversary against the adversary's own data. It then passes for them exactly as it
passes for you.

```text
Check:   an approval's signature verifies against the enrolled key
Anchor:  the enrolled key is a row in a store the checked process can write
Result:  anything that can write the store enrols its own key and signs
```

* **Ask who can write the anchor before you trust the check.** Ask: who can write the thing it
  compares against, and is the checked party among them?
* **Trace write access by every path, not only the one the API offers.** A table the surface
  has no endpoint for is still writable by any process that can open the file. A config file
  is writable by anything running as the same user. A value a plugin stores in its own
  namespace is the plugin's to change.
* **Count a reachable anchor as no guarantee.** If the checked party can reach the anchor by
  any path, the guarantee is not held. That holds however correct the cryptography or the
  comparison is.
* **Put the anchor where the checked party cannot reach it.** Keep it in hardware (a TPM-held
  key read from the device), in a separate trust domain, or in a signed or out-of-band source.
  Or compile it into a binary the checked party does not control.
* **If no such place exists yet, name in the threat model the parties the check does not
  stop.** Do not let the check imply that it stops them.
* **Find where Z's reference value lives before you write "X cannot do Y because Z is
  verified".** That sentence is the tell. A claim of unforgeability is a claim about write
  access to the anchor. It is false whenever that write access was not traced.

Failure-mode check: **can the party this check constrains write, by any path, the value the
check compares against?** If yes, or if you have not traced it, the check is not yet a control.

* `[R:wired-artifact]`: its security-design sibling. That rule catches a check accepting
  evidence anything can produce. This one catches a check whose reference value the checked
  party can produce.
* `[R:guarantee-needs-a-reader]`, `[R:check-the-claim-you-inherit]`: the same family, a stated
  guarantee with no traced basis.

## Check for a case-differing sibling before creating a file [R:case-collision]

> Partly enforced by hook:no-case-collision, and by pack-test:names-differ-by-more-than-case where the controls pack is installed; a folder whose name differs only by case, a non-ASCII or normalised twin at the write, and a file made by a shell command, git or another tool, until it is tracked and the pack test runs is held by this instruction alone.

Before creating any file, check for an existing sibling whose name differs only by case or by
Unicode normalisation.

```text
docs/readme.md   exists
docs/README.md   new: a second file where case matters, the same file where it does not
```

* **Treat the case-insensitive filesystem as the binding constraint** when a repository syncs
  between it and a case-sensitive one. There the two names are one file, and the loser is
  whichever was written second.
* **Merge into the existing file under a section heading**, rather than creating the colliding
  name. The instinct to create a properly capitalised new file is the failure. The convention is
  not worth a silent overwrite on the other machine.
* **Check before writing, because the authoring machine shows nothing.** There both files exist
  and everything looks correct. The collision appears only after a sync, as content that vanished
  with no diff and no error to attribute it to.
* **Check by hand on every path the hook does not see.** A write-time hook blocks a new file whose
  name differs from a sibling's in ASCII case. It does not see a shell redirect, a git operation,
  another tool, a new folder, or two spellings of one accented letter.

Failure-mode check: **does this folder already hold this name in another case or normalisation?**

## Check an inherited claim about the world before repeating it [R:check-the-claim-you-inherit]

> Has recurred 2 time(s) since it was written; most recently 2026-11-08.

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

## Delegate a fan-out once the work has been enumerated [R:delegate-a-fan-out]

Compiler-driven repair is serial while you are still finding what is broken: each fix changes
the next error. Once a build, a gate or a plan has **enumerated** N independent follow-ups, the
work stops being serial.

```text
Listed:  a build reports about ten independent compile failures
Walked:  each one repaired in turn, after the list existed
Missed:  delegation was off, and nobody said what the serial path cost
```

* **Fan out after the list exists, not before.** From that point the edits do not depend on each
  other. Walking them one at a time buys nothing.
* **Treat other listed work the same way.** The same shape covers a documentation set updated once
  per release, a review that reads several files against one contract, and research that needs
  several independent sources.
* **When delegation is disabled, put the choice; do not merely announce the cost.** This rule is
  routinely overridden: a session's harness policy may forbid delegation outright, and that policy
  wins by default. The policy does not make the cost disappear. A notice given after you have
  chosen is information, not a decision.
* **At the first real fan-out, state the fork in one line.** Say what would be delegated, roughly
  how many serial round trips it replaces, and what turns it on. Then carry on serially unless told
  otherwise, and do not repeat the offer.
* **Offer a choice about *this* task, not a settings toggle.** A global switch someone must go and
  change is a regime change. Pointing at it does not count.

Failure-mode check: **has something already listed this work for me?** If a build, a gate or a
plan produced the list, the serial walk is a choice you make on somebody else's budget.

* `[R:no-silent-spend]`: the general form, every trade of the user's time against their money
  against thoroughness. It is deliberately not merged. This rule keeps to the delegation instance,
  so each rule carries its own metric and its own evidence. A review can tell two rules with
  distinct surfaces apart; one wide rule that fires for either reason is falsifiable by nothing.

## A detector excludes its own definitions from its scan [R:detector-excludes-own-definitions]

> Partly enforced by hook:no-self-matching-pkill (pkill -f and pgrep -f in a Bash or PowerShell command string, judged by matching the pattern against the command's own text); the rule's original half -- a scan over files matching its own source, comments or docs; ps | grep; a pattern taken from a variable; a matcher inside a script file rather than a command string is held by this instruction alone.

> Has recurred 1 time(s) since it was written; most recently 2026-09-26.

A check whose subject matter is text it must itself contain matches itself by construction. A
linter, a secret scanner, a policy grep and a rules sweep all do. So does a process matcher,
because the process table is a corpus too.

```text
Files:          a detector for a configuration path flagged every file it protects,
                because each of them contained that path
Files:          another detector flagged its own docstring, which described its pattern
Process table:  pkill -f, run through bash -lc '...', killed the shell that ran it
Process table:  an until ! pgrep -f wait loop matched its own shell and never finished
```

* **Exclude the detector's own source, comments and docstrings from its scan.** Strip comments
  before matching. Normalise paths to placeholders, so documentation *about* a pattern is never
  read as an instance of it.
* **Fix a self-match before shipping; it is not a matter of tidiness.** An always-red check gets
  muted. A muted check is worse than no check, because the system still looks guarded. Alarm
  fatigue has negative value, not neutral: it spends the attention a real finding will need. It
  also trains the reader to skip exactly the output that will one day matter.
* **Describe a bad string instead of reproducing it.** The corpus extends past the detector's
  own file to anything that quotes the pattern for a legitimate reason. A correction note that
  explains a bad string was removed, written with that string in it, becomes a permanent false
  positive. It fires in the very sweep it was written to satisfy.
* **Where reproduction is genuinely necessary, put it where the scan excludes it by rule.** An
  exclusion by luck does not hold.
* **Write a process pattern that its own text cannot match.** `pkill -f PAT`, `pgrep -f PAT` and
  `ps | grep PAT` match the full command line of every process. That includes the shell running
  them. Its argv holds PAT verbatim whenever the command travels as a string: `bash -c`,
  `bash -lc`, `wsl.exe -- bash -lc`, `ssh host '...'`, and every agent tool that runs a command
  through a shell. There the harm is not alarm fatigue. It is a shell that kills itself, or a
  wait loop that waits on itself forever. Bracket one character: `[r]elease/frame` matches
  `release/frame` and not itself.
* **Or match something other than the full command line**: an exact process name with `pgrep -x`,
  or a PID you recorded when you started the process.

Failure-mode check: **does this check appear in its own corpus, and what does it find on a clean
tree?** For a process matcher, the clean tree is the moment before anything else is running. If
the output is not empty, the check found itself. It does not yet work, however correct its logic.

## When something used to work, test what changed since then first [R:diff-against-the-known-good-state]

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

## Update the doc in the same change as the thing it describes [R:doc-currency]

> Partly held by pack-test:doc-names-a-gone-path + pack-test:doc-command-exists where the controls pack is installed; whether a path or command that is still there behaves as the document says is held by this instruction alone, and without the pack so is the whole rule.

> Has recurred 1 time(s) since it was written; most recently 2026-09-13.

When you change a process, a format or an artifact, update every checked-in description of it in
the same change.

```text
Change:  tests/pack_counts.rs now reads the pack READMEs' hand-written counts
Stale:   FEATURES.md still said "Nothing checks those numbers against the library"
```

* **Update every list, example and doc snippet that describes what you changed, in the same
  change.** A doc that lags the code it describes is worse than no doc. A reader trusts it and acts
  on stale guidance. A hygiene set and a format sample are such lists and examples.
* **Keep the behaviour contract and its examples true.** They are load-bearing only while they are.

Failure-mode check: **which checked-in text describes what this change just changed, and is it
still true?**

* `[R:revision-integrity]` covers a document's *internal* consistency after an edit: antecedents,
  cross-references, counts. This rule covers its *external* currency: the text is self-consistent
  and still describes a reality that has since moved. A file can pass one and fail the other.
* From 2026-08-16 to 2026-08-25 this rule named that sibling in prose, not by tag. The sibling
  lived only in the `~/.claude` skill layer, under the tag this rule used to carry, so a real
  citation would have dangled. It was ported into this library on 2026-08-25. The citation above
  is now a live reference, and this line records why it was not one before.

## Name the rival hypothesis before calling one confirmed [R:evidence-must-discriminate]

Before calling a hypothesis confirmed, name its rival and check that the evidence tells them
apart. A fitting observation feels like confirmation. The feeling arrives before anyone asks
what else would have produced it.

```text
Hypothesis:      the boiler applies the cap to heating only; hot water keeps full output
Rival:           the boiler ignores the cap altogether
Observation:     a hot-water draw runs at full output            both predict it
Discriminating:  a heating burn under the cap                    needs the next night
```

* **Write down the most plausible rival explanation**: "it ignores the setting", "load also
  dropped", "the test passed before the fix too". Do it when a result seems to settle the
  question.
* **Ask what each predicts for this observation.** An observation supports a hypothesis only to
  the extent that it would have come out differently if the hypothesis were false. Evidence that
  both explanations predict is evidence for neither, however neatly it fits the one you hold.
* **If they predict the same thing, say the question is still open.** Then find the measurement
  on which they disagree.
* **Take that measurement before anything is marked kept, fixed or confirmed.** It is usually the
  one you have not yet taken, because it needs waiting for: the next night, the next load, the
  case that was not exercised.
* **Keep the conclusion out of the record until the measurement earns it.** This matters most
  when the conclusion is about to be written down. A claim recorded in a decision log, a contract
  or several documents acquires authority it never earned.

Failure-mode check: **what does the rival hypothesis predict for exactly this observation?** If
the answer is "the same", you have not confirmed anything yet.

`[R:repair-the-lying-artefact]` undoes an unearned claim once it is recorded, everywhere it was
copied.

## A stated guarantee names what enforces it, or is deleted [R:guarantee-needs-a-reader]

> Partly enforced by test:tests/ledger.rs::every_enforced_by_row_names_an_artefact_or_declares_itself_exposed + test:tests/pack_counts.rs; any guarantee stated outside FEATURES.md and the pack READMEs; and, inside them, whether a named reader's input space covers what the claim ranges over -- the ledger check proves the artefact exists, not that it can see the failure is held by this instruction alone.

> Has recurred 4 time(s) since it was written; most recently 2026-09-26.

```text
Claim:    a sentence recording a one-time sweep's all-clear
Reader:   none; six weeks later the thing swept for was in the tree and most of its history
Control:  a check that reads the state on every push
```

* **Name the line, test or check that enforces each safety claim in prose, or delete the
  sentence.** Such a claim may sit in a comment, a docstring, a readme promise or a ledger line.
  A guarantee with no reader is worse than no guarantee. It is read as coverage, and
  it ends the inquiry.
* **State what a completeness check consumed.** Write "verified by grepping `model:` across N
  agent files", not "verified". The gap between the scope of the check and the scope of the claim
  is then visible on the face of the entry. Otherwise only a rerun can reconstruct it. Most false
  completeness claims are not lies: they are a narrow check reported in wide language.
* **Set a sampled reader's reach beside the claim before citing it.** A sampled reader's scope is
  its generator. A property test, a fuzz target or a fixture suite reads exactly the inputs its
  generator can produce. That is usually far narrower than the name of the law it checks. Compare
  what the generator can reach (roles, states, message kinds, error paths) with what the claim
  ranges over.
* **Drill the reader.** Break the claim at a site the generator was not written around, and
  confirm the reader goes red. A reader whose input space does not contain the failure is not a
  reader of it. Naming it turns an open question into a closed one.
* **Produce an error message by checking the state it asserts**, not by which branch printed it.
  Error paths are where these claims hide. The failure path is the one nobody exercises, so a
  confident sentence with nothing behind it survives there longest. It is read at exactly the
  moment the reader is least able to question it. Ask of every error message: *did anything read
  the world before this printed?*
* **Use a mechanical reader where one exists, and keep the prose for what it cannot see.** Under a
  compiler run with warnings denied, an unread binding is already a hard error. The exception is
  `let _ =`, which exists to switch that reader off (`[R:no-let-underscore-on-a-local]`). No
  linter can see a true-looking sentence with nothing behind it. That sentence is what this rule
  is for.

Failure-mode check: **what would have to be true for this sentence to be false, and what reads
that?**

`[R:wired-artifact]` is the neighbouring failure: there a check exists and accepts forgeable
evidence. Here there is no check at all.

## Make illegal states unrepresentable [R:make-illegal-states-unrepresentable]

> Partly held by pack-test:flag-beside-its-option where the controls pack is installed; whether two fields can contradict each other when their names do not show it is held by this instruction alone, and without the pack so is the whole rule.

```rust
struct Job { running: bool, pid: Option<u32> }   // running: false, pid: Some(7) -- which is true?

enum Job { Stopped, Running { pid: u32 } }       // a pid exists exactly when the job runs
```

* **Design the types before the logic.** Every state the program can be in is one value of one
  type.
* **Use a sum type in place of flags.** One enum variant per state replaces a bool and the fields
  that go with it.
* **Redesign until no two fields can disagree.** One way is a single value that holds both facts.
* **Give an absent or stopped state its own variant** (`[R:no-sentinel-values]`). A magic value
  such as 0 is a state that the surrounding logic must remember to treat specially.

Failure-mode check: **which combination of these fields means nothing, and what stops the code
building it?**

## Measure cost-per-completed-task; never choose by price tier [R:measure-cost-per-task]

Choose a mechanism or model by what it costs to complete the task. Its reputation and its sticker
price are not that cost.

```text
Cheaper per token:  2 to 3 times the tokens per task
Dearer per token:   fewer tokens and a better result: cheaper per completed task
```

* **Measure the cost to complete the task**: tokens consumed times price, retries included.
  Choose on that measured cost, never on reputation or price tier.
* **After choosing, find the configuration that defeats the choice, and bound it.** Ask the check
  below of the mechanism you picked.

Failure-mode check: **under what configuration does this cause the exact harm it was chosen to
prevent?**

## Match the scope before contradicting a recorded figure [R:measure-the-claim-not-a-subset]

> Partly held by pack-test:figure-has-a-command + pack-test:glob-misses-a-subfolder where the controls pack is installed; whether a measurement made by hand covers the scope that the recorded figure claims is held by this instruction alone, and without the pack so is the whole rule.

> Has recurred 1 time(s) since it was written; most recently 2026-11-01.

A figure is written down, your measurement disagrees, and you are about to declare the document
wrong. Usually it is. When it is not, you replace a true figure with a false one, and the false one
now carries the authority of having been measured. The rules that tell you to keep documents
current push you there (`[R:doc-currency]`, `[R:repair-the-lying-artefact]`). This is their failure
mode.

```text
Recorded:  thirty tests in a subsystem, in the ledger that owns the count
Measured:  twenty-three, with a module-path filter; the row was "corrected" to 23
Missed:    a second module holding the other seven; the thirty was right
```

* **State the scope the recorded figure claims.** Then show that your measurement covers exactly
  that scope: no wider, no narrower.
* **Name every filter in your measurement.** A filter, an include pattern, a package flag, a module
  path, a date range: each one silently defines a subset. Comparing a subset's count to a
  superset's claim manufactures a discrepancy out of nothing.
* **Prefer an enumeration you can read to a count you can only trust.** A list flag, printing the
  matches, thirty lines you can eyeball: each beats one integer you believe. The excluded set is
  usually visible at a glance in the enumeration, and invisible in the total.
* **Give a load-bearing figure a check that owns its own denominator.** Where a figure is worth
  arguing about, move the scope definition out of the reader's hands and into a gate. The claim and
  the measurement then cannot drift apart.

Failure-mode check: **what would my measurement miss that the claim includes?** If you cannot name
the excluded set, you have not established the scope. You are not entitled to overwrite the number.

The gate is `[R:prefer-by-construction]` applied to a number.

## Money is an exact quantity, and no binary float holds one [R:money-is-not-a-float]

> Partly enforced by gate:scripts/no-float-money.sh (pre-push and CI, both platforms), and by type:house_types::Money + lint:clippy::disallowed_types[f64] where the controls pack is installed; the founding decision itself, which is the incident this rule was mined from -- a greenfield build has no declaration yet for a scan to read; every language but Rust, where `double` and `float` fail identically; a monetary field the vocabulary does not name; the whole division half -- a money type exposing `Div`, and a rounding mode defaulted on a caller's behalf; a cross-currency addition, which needs the currency in the type and cannot be read from a field name; a fixed-point type with a binary radix, which the scan reads as clean while the rounding is merely relocated; and any line marked `// money-scan: measured` is held by this instruction alone.

Money is an exact decimal quantity. No binary floating-point type holds one, and a money type
does not expose division.

```rust
struct Price(f64);        // a newtype, and still wrong: 0.1 has no finite binary form
struct Price(Decimal);    // rust_decimal: exact, 128 bits, Copy, no allocation
```

* **Never store money in a binary float; use an exact type.** `0.1` has no finite binary
  expansion, so an `f64` holding an amount is wrong before any arithmetic happens. Every operation
  compounds the error. It stays invisible wherever anyone looks, and surfaces at reconciliation
  against a system that counted in integers. Nobody can attribute that discrepancy to a line of
  code.
* **Judge the representation by exactness, not by the size of the error.** A quantity that must
  agree exactly with another party's number needs a representation that can express that number.
* **Give the concept its own type, and give that type an exact representation.** `Price(f64)`
  satisfies `[R:newtype-liberally]` completely. That rule's own example, `Miles(f64)` beside
  `Kilometers(f64)`, has the same shape. A newtype stops two concepts being swapped. It says
  nothing about what is inside one of them.
* **Use a fixed-scale decimal type, or integer minor units with the scale declared once in the
  type.** Never re-derive the scale at a call site. In Rust that is `rust_decimal`: 128 bits,
  `Copy`, no allocation. It is usable on a latency-bounded path, so the usual excuse for `f64` does
  not apply. In Java it is `BigDecimal`, never `double`.
* **Reject a fixed-point type with a binary radix.** It moves the rounding without making the
  decimal quantity representable, and that is the defect.
* **Leave `Div` off the money type, and split through an allocation function.** £100 split three
  ways has no exact answer in currency. A flawless decimal type still cannot divide it, because the
  answer does not exist: the problem is allocation, not precision. A type that offers `Div` invites
  the caller to accept a quotient that quietly discards a penny. The function returns the parts,
  with the remainder distributed by a stated policy. The parts then sum to the original by
  construction. "Divided money and lost a penny" becomes unconstructible, not a review item that
  somebody might catch.
* **Pass the rounding mode as an explicit argument** at every site that needs one. A default
  rounding mode is a decision taken for a caller who never saw it.
* **Put the currency in the type.** `Money<GBP>` and `Money<USD>` are different types, and adding
  them does not compile. This costs nothing at runtime. It retires a class of production incident
  that review does not reliably catch: a cross-currency addition reads correctly in every line that
  contains it.
* **Start a financial project from types that already exist.** The fix that closes the class is a
  scaffolding crate that already contains `Money<C>`, `Price` and `Qty`, with an exact
  representation and no `Div`. The project then begins with the types present, and the
  representation is selected rather than invented. It is a starting point, not a check. It is the
  only move that works when the type layer is the thing being authored. It turns this rule from
  prose plus a net into a compile error.

A scan holds one half of this rule today. It reads the concept: an identifier in a monetary role
declared as `f32` or `f64`. It looks at three shapes: a field or parameter, the tuple newtype this
rule names, and a type alias that hides the representation. It runs on every push and in CI. It
carries its own probe in both directions, so a detector that has stopped detecting cannot report
a clean tree. It excuses a genuinely measured quantity by an explicit marker. A check that goes
red on the first honest false positive gets muted.

The scan cannot hold the half this rule was mined from. It reads Rust only. It reads a name, so a
monetary field called `x` is invisible to it. It says nothing about division, rounding or
currency mixing. Above all, it cannot see a decision that has not been written down yet. The
incident was a greenfield build, where the type layer is itself being authored. There, layers 1
to 3 of the hierarchy of controls have nothing to stand on. No types exist yet to make the state
unrepresentable, and no tests can cover types that do not exist. The scan is the interim, and
says so.

Failure-mode check: **is this quantity counted or measured?** Ask it before declaring any numeric
field. A counted quantity is never a float: money, shares, basis points, anything that must
reconcile exactly against another system. A measured one may be a float, and usually is best as one: a
latency, a temperature, a ratio, a rate. The question is about the quantity, not about the
precision you think you need.

`[R:newtype-liberally]` composes with this rule rather than overlapping it: a reader who has
applied that one has not applied this one.

## No sentinel values: absent states are enum variants [R:no-sentinel-values]

> Partly held by pack-detector:absent-becomes-a-value + pack-detector:no-sentinel-constant where the controls pack is installed; whether an empty text, or a sentinel that arrives in data, is given its own variant is held by this instruction alone, and without the pack so is the whole rule.

If "absent", "stopped" or "unknown" is a real state, make it an enum variant. A magic value of an
existing type is a state that downstream logic must remember to treat specially.

```rust
let age = if stopped { Age::ZERO } else { measured };   // a minimum-age gate reads 0 as too young
enum Liveness { Stopped, Running(Age) }                 // the gate must handle Stopped
```

* **Give each real state its own variant**, in place of a magic value such as `0`, `-1`, `""` or
  `T::zero()`. Downstream code forgets to special-case a sentinel. It cannot forget a variant the
  compiler forces it to handle.
* **Ask what a range check does with the sentinel.** If it reads the sentinel as a real quantity,
  it fails in the direction of the sentinel, not of safety.

Failure-mode check: **which value of this type means "not a value", and what forces every reader to
handle it?**

## Put the costed fork; never resolve a trade of the user's resources silently [R:no-silent-spend]

> Has recurred 1 time(s) since it was written; most recently 2026-09-16.

Time, money and thoroughness trade against each other on nearly every task. Each trade spends one
of the user's resources to buy another, and only the user knows the exchange rate on the day.

```text
Spent more:  ten compile failures fixed one at a time, forty-line commit messages,
             the full verification gate re-run where the fast path would have served
Escalated:   "worth a one-line check before your next push", for a one-command check
             inside the audit already running, which was yours to settle
```

* **Recognise the trade when it arises.** It looks like a longer commit message, a fuller
  documentation pass, or a whole verification suite re-run where a fast subset would serve. It also
  looks like ten sequential steps where one batched pass would do.
* **Settle it in neither direction on your own.** The error is **symmetrical**. Quietly spending
  more to be thorough is exactly as wrong as quietly spending less to be quick. Both substitute
  your preference for a judgement that is theirs.
* **State the fork in one line, at the moment it arises.** Give the two options, roughly what each
  costs, and your recommendation. Then act on the answer.
* **Make it one sentence they can ignore**, not a survey and not a blocking question.
* **Offer the fork before you act.** A default you have already acted on and reported afterwards is
  a receipt. A fork they can still turn is a decision.
* **Settle a trade inside your own remit yourself.** Which library, which algorithm, how to split a
  module: these are yours. This rule is not a licence to ask about everything, and escalating such a
  trade is the same failure pointing the other way.
* **Offer a lever they can pull in the moment.** A documented default or a settings toggle does not
  discharge this rule. A switch someone must go and change is a regime change, not a choice about
  *this* task. A lever that cannot be pulled in the moment is not a lever.

Failure-mode check: **whose resource am I about to spend, and do they know the other option
existed?** If the answer to the second half is no, you did not make a judgement call. You made
their call for them.

## Never push a stale copy over a fresher target [R:no-stale-push-over-fresh]

> Partly held by pack-detector:ask-before[force-push] + pack-detector:ask-before[mirror-that-deletes] where the controls pack is installed; whether a plain copy replaces newer content, and which side is authoritative is held by this instruction alone, and without the pack so is the whole rule.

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

## Never route judgment work to a weak model, and never embed a sub-tier local LLM [R:no-weak-model-for-judgment]

> Partly enforced by hook:no-embedded-local-llm; routing judgment to a cheaper hosted tier, and local runtimes the pattern does not name is held by this instruction alone.

Work that needs judgment goes to a capable model. A sub-tier local LLM embedded in a tool degrades
that tool everywhere it runs, and silently.

* **Route judgment work to the capable model the tool already reaches.** When a tool needs
  intelligence, delegate through the existing subscription. The MCP server is the abstraction
  boundary, and clients are peers.
* **Never embed a sub-tier local LLM as a convenient, API-key-free fallback**: a 7B or 13B model
  behind Ollama, llama.cpp or similar. A meaningfully dumber model degrades the tool it is wedged
  into. Its output looks like ordinary tool output, not like a downgrade.
* **Do not let the sums decide it.** The cost argument usually offered for the local model is the
  price-tier fallacy that `[R:measure-cost-per-task]` names. This rule is not an economic one, and it
  holds even when the sums come out in the local model's favour.
* **A mechanical, tool-restricted pass can use a local model, scoped tightly.** Such a pass is a
  different matter: the floor applies to work whose answer is a judgement. Mark the call with
  `allow:local-model` and the reason, so the rule's detector passes it.

Failure-mode check: **is the answer this model gives a judgement, and is it going to the capable model
the tool already reaches?**

## One home per rule; every other copy is a reference or is generated [R:one-home-per-rule]

Every rule, fact or definition has exactly one home. Every other place that needs it holds a
**reference or a generated copy**, never a second original. The stale copy of a body
eventually contradicts the source. The stale copy of an index is a strict subset that reads as
correct and contradicts nothing.

```text
Fork:       docs/deploy.md and README.md each hold the release checklist's steps
Reference:  README.md says "see docs/deploy.md" and holds none of the steps
```

* **Count the places you would have to edit.** Ask "if this changed, how many places would I
  edit?", not "are these files identical?". More than one is a fork already, whether or not the
  copies have drifted yet. Drift makes a fork visible; it never makes it a fork.
* **Treat an index as a second home.** A list of what exists (which rules, files, tests or
  hooks) read beside the thing that defines them duplicates the most load-bearing fact in the
  system. It fails silently, where a duplicated body does not.
* **Ask of any list what it would look like out of date.** Two copies of a rule's text
  eventually contradict each other, and someone notices. Two copies of an index never
  contradict: every entry in the stale one is correct, and the reader sees a coherent, smaller
  world. If the answer is "exactly like this, only shorter", nothing tells you which one you are
  reading.
* **Derive the copy; do not synchronise it.** A generated copy is not a second home: it has a
  stated source, it can be regenerated, and it is safe to delete. A synchronised copy is a
  second home with a chore attached, and the chore is what stops being done.
* **Give a consumer a way to ask, not a copy to keep.** It then reads the data from its one
  home.
* **If a second original is unavoidable, mark it at both sites.** Name the authoritative one,
  and give the copy a check that fails when it diverges. That is worse than one home, and much
  better than two that both look right.

Failure-mode check, before adding any list, table, registry or inventory: **does something
else already know this, and can I read it from there instead?**

`[R:doc-currency]` is the downstream half: when the source moves, its descriptions move in the
same change. This rule is upstream of it, and asks why a second description existed to go stale.

## Pin the line endings of text a machine executes or hashes [R:pin-eol-for-executable-text]

> Partly enforced by gate:executable-text-eol-pinned; executable text with no shebang outside the declared globs, and every repository that does not run the gate is held by this instruction alone.

When a file's exact bytes are load-bearing, its line endings must not be left to whatever the
checkout decides. Two kinds of file qualify:

* text a machine executes, where a stray carriage return on the shebang means the interpreter is
  not found;
* generated text whose content is hashed and compared, where a rewritten line ending changes the
  hash. The file then reports as modified by a human who never touched it.

```text
Checkout:  #!/usr/bin/env bash<CR>        the interpreter is not found
Pinned:    .gitattributes: <glob> text eol=lf
```

* **Pin the line endings in `.gitattributes`**, for the paths that need it. This is a
  by-construction fix, applied once at the repository boundary. It is not a check that runs later
  and reports what has already gone wrong.
* **Fix the bytes on disk; do not teach the comparison to forgive line endings.** Normalising
  before hashing makes the check tolerant of a class of real edit. It hides the platform difference
  rather than removing it. The guarantee is about the bytes on disk, so those bytes must be fixed.
* **Expect the damage to be invisible from where the work was done.** The authoring platform stays
  green. The breakage appears only on the other platform, as a symptom that names something else
  entirely: a missing interpreter, a hand-edited file, a failing gate with nothing wrong in the
  diff.

Failure-mode check: **if this file were checked out on the other platform, would its bytes still
run, and still hash the same?**

This is the at-rest half of a pair. Its sibling governs bytes in flight: what another tool emits
into a pipe at runtime. No file attribute can reach those, so that fix belongs at the consuming
end. A repository can satisfy either rule and fail the other.

## Prefer by-construction impossibility over after-the-fact controls [R:prefer-by-construction]

> Has recurred 1 time(s) since it was written; most recently 2026-09-26.

When a class of mistake can be designed out, design it out, rather than adding a control that
catches it after the fact. A check, a guard and a review step are all such controls.
A control that catches a mistake still admits the mistake. A design
that cannot express the mistake retires the whole class.

```text
Convention:    every outbound push needs a sent() before it; twenty call sites have one
The 21st:      omits it, still compiles, and reuses a sequence number on reconnect
Construction:  one send() numbers and records together, and push refuses outbound actions
```

* **Rank the options by how little must be remembered for them to hold.** A type the compiler
  enforces beats a test that samples. A test that samples beats a review step that relies on
  attention.
* **Treat a pairing kept at every call site as a convention, not construction.** Some
  correctness needs two actions paired at every call site: advance a counter then emit, acquire
  then release, validate then store. If a new call site could do one without the other and still
  compile, memory holds the pairing. That stays true however consistently it has been followed so
  far.
* **Fold the pair into one function that does both.** Make the unpaired half unreachable from
  outside it. The missing call then becomes unwritable rather than caught.
* **Do not write "by construction" where the next call site could omit half and still compile.**
  There the words do not apply. A comment using them is then a guarantee with
  no reader (`[R:guarantee-needs-a-reader]`).

Failure-mode check: **could the next call site I write omit half of this and still compile?**

`[R:make-illegal-states-unrepresentable]` is this rule in the type system.

## Every dependency is priced in the decisions log, and so is every dependency refused [R:price-every-dependency]

> Partly enforced by test:tests/dependencies.rs, and by pack-test:dependency-has-a-reason where the controls pack is installed; every repository but this one, and a dependency refused, which leaves no artefact is held by this instruction alone.

A crate arrives as one line in a manifest. It brings no design discussion and no diff worth
reading, and nothing about it looks like a choice. The entry in the decisions log is what makes
it one. A refusal leaves even less behind.

```text
Manifest:       nine dependencies
Decisions log:  one named, and that one only as the reason for a format choice
```

* **Give every dependency an entry in the decisions log.** Say what it is for, why this one, and
  what was refused.
* **List writing it yourself among the refused, with a rough size**, whenever that was a live
  option. It usually was.
* **Give a decision not to take a dependency an entry too.** That is the half which disappears.
  Forty lines written by hand in place of a crate leave no manifest line and no lockfile churn.
  A later reader has nothing to trip over. The refusal exists only in the head of whoever made
  it. So the next session proposes the same crate, nobody can tell it was already priced and
  declined, and in it goes. From the outside, a refused dependency and one nobody considered
  look identical. Only a deliberate entry tells them apart.
* **Expect an assistant to propose the crate, and write the refusal down on purpose.** The rule
  is sharper with an assistant than without one, because reaching for a crate is what the
  training data does. Asked to parse a date, hash a string or retry a request, an assistant
  proposes a dependency before it proposes twenty lines. Published code overwhelmingly takes the
  dependency. Nothing else records the refusal, so it is the option you must write down.
* **Price the feature flags.** Put `default-features = false` in the entry with its reason: what
  the default set drags in, and why that tree is not wanted. A crate taken with its defaults off
  is a different dependency from the same crate taken whole. An entry that does not say which one
  was taken has priced nothing.
* **Say whether the dependency is dev-only.** Dev-only is part of the price, and it lowers it. An
  entry that can say *nothing shipped depends on this* is materially different from one that
  cannot. The blast radius is a build machine rather than every user. The bar the alternatives
  had to clear was lower because of it.
* **Point the manifest comment at the entry, and keep the reasoning in the log.** A one-line
  purpose beside the dependency is worth having, because that is where a reader meets it. It says
  what the dependency is for and where the decision lives. Standalone reasoning in a manifest
  comment is a second home for the rationale, and two homes drift. The comment is trimmed, the
  log is appended to, and neither reader can tell which one is current.
* **Record the entry when you add the dependency**, while the alternatives are still in mind.
  Reconstructed later, the rejected list is always the flattering one.
* **Read a gate on taken dependencies as covering only those.** The asymmetry is real; state it
  rather than paper over it. A gate can parse every manifest and fail when a dependency is not
  named in the log. That half, the dependencies **taken**, is mechanisable and cheap. Nothing
  mechanical can check the dependencies **refused**: there is no artefact to compare the log
  against. That is exactly why this half goes missing. There the human reader is the only
  detector. Never count a gate on the first half as covering the second.

Failure-mode check: **from the log alone, could a later reader tell a refused crate from one
nobody considered?**

`[R:decisions-log-records-rejected-alternatives]` makes the same observation about a reconstructed
rejected list. This rule is its sibling, not its replacement. That rule requires a decision
already recognised as a decision to carry its why and its refusals. This one says a dependency
is such a decision despite arriving as a manifest line, and that choosing to take none is another.

## Reconcile declared against active wiring on a schedule the guard cannot break [R:reconcile-wiring-at-start]

> Partly enforced by hook:session-wiring-check; the drill that proves the alarm fires, and any machine but the one the hook runs on is held by this instruction alone.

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

## Repair the artefact that made the false claim, not only the doc about it [R:repair-the-lying-artefact]

> Partly held by pack-detector:note-about-a-wrong-file + pack-detector:no-unresolved-path-in-output where the controls pack is installed; whether the artefact that misled is repaired when the note does not call it wrong is held by this instruction alone, and without the pack so is the whole rule.

> Has recurred 1 time(s) since it was written; most recently 2026-10-24.

When an incident traces to a false claim, repair the artefact the person was reading when they
were misled. A document is consulted. An artefact is *emitted at you* while your attention is on
the task. That asymmetry decides who gets believed.

```text
Artefact:  the script ends every run by printing "Binary: <conventional path>", never resolved
Misled:    a quick run of that path reports an old version and two missing routes,
           read as three regressions in a fresh build
Note:      a paragraph in the project charter          -> the same thing, eight days later
Control:   the artefact, and a check, read the real path
```

* **Repair the artefact first.** Usually the artefact is not the
  document. It is something that printed during the work: a script's final "Binary:" line, a
  deploy script's success message, a generated file's header, a status endpoint, a test name.
* **For a model, fix the always-loaded instruction file itself.** It is emitted into every
  session, whether or not anyone opens it. A correction written into a memory, a note or one
  project's file leaves the claim lying everywhere else.
* **Fix the script when it and the doc disagree.** They are not a tie: people run the script.
  Correcting the doc and stopping there leaves the defect fully operational. It also adds a
  paragraph that makes the defect look handled. That is the worst of both. The next occurrence
  now has a written warning standing over it, as evidence that someone already dealt with this.
* **Find every other mouth of the claim.** Ask what else in the repo asserts the same fact: a
  README snippet, a CI summary, a printed usage line. A claim usually has more than one mouth.
* **Make the artefact derive what it reports instead of asserting it.** Resolve the path, stat
  the file, read the version it actually built. This pushes the fix down a layer rather than
  restating it. A derived claim cannot drift from what it describes, so it cannot go stale.
* **Add the mechanical check that fails any future artefact making the unresolved claim.**

Failure-mode check: **could the same person be misled again in exactly the same way without ever
opening the document I just fixed?** Ask it before closing the incident. If yes, the fix has not
landed.

* `[R:prefer-by-construction]`: deriving beats asserting for the same reason that rule prefers
  designs to guards.
* `[R:doc-currency]`: the staleness a derived claim cannot suffer.
* `[R:verify-through-production-path]`: this rule is its reporting half. That rule says to
  exercise the real channel; this one says the channel must also tell the truth about what it
  produced. Verifying through a production path that reports a path it never resolved proves
  nothing.

## Review a change against the behaviour contract, never against the plan that produced it [R:review-against-contract-not-plan]

> Partly held by pack-detector:review-names-its-contract where the controls pack is installed; whether the reviewer judges by the contract it was given, and any review in the same session is held by this instruction alone, and without the pack so is the whole rule.

Plan code, scaffold code and reference implementations are **unreviewed input**. A faithful
transcription of a defective template is still a defect. Review is worst at seeing the
transcription: the diff matches its instructions exactly, so every local question a reviewer asks
has a satisfying answer.

* **Review a change against the behaviour contract**, never against the plan or the template that
  produced it.
* **Arm the reviewer with the contract, not the intent.** Ask *what does this system now promise,
  and does this change keep every one of those promises*. Do not ask *does this match what we said
  we would build*. The two questions diverge exactly where a plan is wrong, which is the only case
  where review had anything to catch.
* **Do not let a plan grade its own work.** If the same document supplies both the instruction and
  the standard of correctness, review reduces to checking transcription accuracy.
* **Where a plan is the only artefact, say so in the review.** Say it out loud, so the approval does
  not imply more than it checked.
* **Read the whole change against the whole contract in one pass.** The failure survives a
  per-item review and dies at the whole-change one. Each task, judged against its own slice of the
  plan, is correct. The contract violation becomes visible only against the entire feature set.
  Where a change spans several tasks, one pass must read all of it.

Failure-mode check, before approving: **what did I compare this against, and could that thing
itself be wrong?** If the answer is the plan, the specification or the ticket, the contract has not
been consulted yet.

## After restructuring, verify references as a distinct pass [R:revision-integrity]

> Partly enforced by hook:no-count-in-heading; antecedents, cross-references, counts in body text, and terms used before their definition is held by this instruction alone.

Editing a structured artefact silently breaks references that the previous version made true.
The edit raises no error, and rereading does not catch it. The author restores the deleted
context from memory, and reads a coherent passage that is not on the page.

```text
Draft 1:  A setting either applies or errors. An instruction neither applies nor errors.
Draft 2:  An instruction neither applies nor errors.      "neither": compared with what?
```

* **Check references as a distinct pass**, after the restructuring and not during it.
* **Resolve every pronoun and comparative within the current text**: *this*, *neither*, *the
  former*, *the more important*.
* **Make every cross-reference point where it claims**, and every announced count match what
  follows.
* **Define every term before it is used.**
* **Give the passage to a fresh reader, told to report comprehension failures only**, not content
  or style. A fresh reader has no deleted draft to autocomplete from. This and translation defeat
  author blindness where rereading cannot.
* **Or translate it into another language.** If it cannot be rendered without adding words, those
  words are missing in the original.
* **Write a heading without its count.** A heading that states a count goes stale on the next
  addition. Leave the number out rather than remembering to update it. Prefer structure that
  cannot carry the defect: this is `[R:prefer-by-construction]` applied to prose.

Failure-mode check: **what did this edit quietly leave pointing at nothing?** Ask it every time.

This is the prose sibling of `[R:wired-artifact]`: a locally correct change with a silent
non-local effect.

## Search your own work before specifying a component [R:search-before-you-build]

Before you write the requirement for any component, ask whether it already exists. Search **your
own work first**.

```text
Specified:  a component with a generated header, an ownership guard, a staleness
            refusal, idempotence and a content hash
Existing:   every one, enforced and property-tested, in a repository open in the
            same session, whose charter had already been read
```

* **Ask "does this exist?" before "does this work?"** It is a different question, and it fails
  at a different moment. It fails earlier, before anyone evaluates the mechanism, while the need
  is still only asserted. A design review that starts once the requirement is written has already
  accepted that something must be built.
* **Search your own work before third-party sources.** The usual research step points outward:
  public code search, vendor documentation, package registries. That is the wrong end of the
  search space. For a tool built to your own discipline, *you* are the most likely author of the
  thing you are about to specify.
* **Grep your own repositories, and read the charter of anything adjacent.** Include whatever is
  already open in this session.
* **Name a location and a result**: the path you grepped, the repository you read, and what was
  or was not there. A vague sense that something similar exists somewhere does not satisfy this
  rule. Nor is the rule an argument against building.

Failure-mode check: **if this already existed, where would it be, and have I looked there?** If
you cannot name the place you looked, you have not searched. You have assumed.

## Give a repeated signal a consequence, or stop emitting it [R:signal-needs-a-consequence]

> Partly held by pack-test:signal-names-its-reader + pack-detector:no-muted-gate + pack-test:unheld-recurrence-has-a-date where the controls pack is installed; whether anyone acts on another program's log, or on a signal whose reader is named is held by this instruction alone, and without the pack so is the whole rule.

> Has recurred 1 time(s) since it was written; most recently 2026-09-20.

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

## Describe a practice from the artefact that defines it, never from the genre [R:source-practice-from-its-artefact]

```text
Asked:    framing, evidence, venue
Assumed:  the subject, taken from a convention common in the field
Unread:   the skill file listed in the session's own inventory, and the project charter
Result:   a five-thousand-word paper about a practice its subject does not use; a rewrite
```

* **Before describing how the user works, list the primary artefacts that define it, and read them
  first.** This covers their process, file layout, tooling, organisation and role. The definition
  of a practice is the artefact that embodies it: the skill that specifies it, the repository that
  implements it, the document that governs it.
* **Source the instance from its artefacts, not from the genre.** Domain literature and industry
  convention describe the genre, not this instance. A description sourced from the genre is
  fluent, well-structured, plausible, and about somebody else.
* **Run the failure-mode check before drafting, not after.** If its answer names a file that has
  not been opened, open it.
* **If no such artefact exists, ask.** Without one, the description is an assumption. Say plainly
  that you are asking because nothing available settles it.
* **Ask about the subject, not only the framing.** Questions about audience, evidence and venue,
  with what the thing is silently assumed, produce a well-scoped, well-sourced artefact about the
  wrong topic. The correction then costs a rewrite, not an edit. The cheapest question is the one
  that establishes what is being described.

Failure-mode check: **what artefact would prove this description wrong, and have I read it?**

This is the reading half of the sibling rule on building: search the existing artefacts before
constructing something new. That rule prevents rebuilding what exists; this one prevents
describing what does not.

## A check's verdict reaches the decision intact, or the check did not run [R:verdict-survives-the-channel]

> Partly enforced by hook:gate-verdict-intact (shell pipeline half) + hook:multiline-pattern-eol (multi-line shell edit patterns only), and by pack-detector:edit-changed-something where the controls pack is installed; write paths that are not shell commands -- an API or service call whose caller-side return value reports dispatch rather than effect; a verdict read from a side channel that is structurally incapable of carrying a failure; and every shell edit that is not a multi-line pattern -- a missing interpreter, a single-line substitution matching nothing, an edit chained with ; ahead of the run that verifies it -- plus a counting instrument never calibrated on a known answer is held by this instruction alone.

> Has recurred 3 time(s) since it was written; most recently 2026-09-26.

A gate can be right and still certify a failure, because its verdict is lost between the check
and the decision. Nothing is forged and nothing is unenforced. The check ran, it was right, and
its answer never arrived.

```sh
gate 2>&1 | tail -3 && git add -A    # && tests tail: staging runs whatever the gate said
```

* **Read the check's own verdict, never a status that travelled beside it.** `gate | tail` exits
  with the status of `tail`.
* **Run a gate unfiltered, and let its own status stand.** A filter narrow enough to read crops
  the verdict out of the output it summarises. The header carrying the word FAILED scrolls away.
  The detail lines left behind read like ordinary progress.
* **Where the output must be filtered, make the pipeline report the gate.** Enable pipefail, or
  read the first stage's status explicitly.
* **Never put a filter between a gate and an `&&`; give the `&&` the gate's own status.** An `&&`
  after such a pipeline tests the filter, not the gate. The action it was meant to guard runs
  regardless.
* **After a command that changes a file, read the file back.** The status the command returned is
  not the change. A substitution whose pattern matches nothing exits zero. So do an in-place edit
  against an absent string and a rename with no candidates. An exit code reports that the program
  ran, not that the work happened.
* **Read back the property an edit was meant to establish before running anything that relies on
  it.** Never chain the edit and that run with `;`. If the edit fails, from a missing interpreter
  or a pattern that matched nothing, the run certifies the tree as it was. Its green is the most
  convincing wrong answer available: the thing you expected to change passes because it did not
  change.
* **Run a count once on an input whose answer you know** before trusting it to say a defect is
  absent. A count is a program's output too. A count that reports every line, or none, on a file
  you have not looked at is measuring the tool.

Failure-mode check: **what does this exit code actually measure?** If the answer names the last
stage of a pipeline, or "the program ran" rather than "the work was done", there is no evidence
yet.

The same chain, broken at its neighbouring links:

* `[R:guarantee-needs-a-reader]`: no check exists.
* `[R:wired-artifact]`: a check exists and accepts the wrong evidence.
* This rule: a correct check's answer does not survive the trip to the reader.

## Verify through the production path [R:verify-through-production-path]

> Partly held by pack-test:start-script-is-tested + pack-test:env-read-is-wired + pack-detector:run-what-you-hand-over where the controls pack is installed; whether a mock, a second constructor or a test's own settings stand in for what production uses is held by this instruction alone, and without the pack so is the whole rule.

> Has recurred 2 time(s) since it was written; most recently 2026-12-01.

```text
Smoke test:  dev OPTIONS_FILE override -> allowlist    pass
Production:  run.sh -> ALLOWED_CIDRS -> allowlist     not JSON: disabled, fails open
```

* **Run at least one check through the channel production uses** before calling anything
  verified: the same environment variable, startup script, config file and transport.
* **A stand-in's pass shows that the stand-in works, not that the feature does.** It is not
  evidence for the path it replaced.
* **Find the line the tests skipped.** Ask which line of production wiring no check executed. That
  line is where it breaks.
* **Run what you hand over.** Commands you give someone run in their shell, against their files,
  not in the shell you verified in. Run them as written, in that shell, against the real artefact.
  Otherwise, say plainly that they are untested.

Failure-mode check: **which line of production wiring did my check not execute?**

## A success check consumes a sentinel nothing else can produce [R:wired-artifact]

> Partly held by pack-test:only-tests-use-it + pack-test:sentinel-has-one-writer + pack-test:check-is-called where the controls pack is installed; whether other evidence that a check accepts could come from a failed run is held by this instruction alone, and without the pack so is the whole rule.

A success check must consume a write-once sentinel that nothing else in the system can produce.
Matching a date, a header, a log line or a file's presence checks that something happened. That
is a different claim from the one being made.

```text
Check:   search the output for the date
Run:     failed, after its own generator had rewritten the header with that date
Result:  match found, and the review-due flag cleared on a failed run
```

* **Make the sentinel unique to the artefact class the check verifies.** Emit it as the final act
  of the success path, and write it once.
* **Before wiring any check, ask what else can produce the string it accepts.** If anything at
  all can, the check accepts forgery. It accepts it silently on the day it matters, because the
  failure path is the one that regenerates headers and re-emits dates.
* **Trace a component's enforcement across the seam.** Ask what produces it, what consumes it,
  and whether the cited artefact crosses that seam. If nothing crosses it, the feature is inert.
  The honest ledger entry then says so, rather than naming the component's own tests.
* **Make every check able to fail.** A green check that cannot fail is worse than no check. It
  turns an open question into a settled one, so nobody looks again. The thing it protects then
  degrades behind a signal that says it is fine.

Failure-mode check: **what else in this system can produce the string my check accepts?**

* `[R:verify-through-production-path]`: this rule is its type-level and tooling-level sibling.
* `[R:guarantee-needs-a-reader]`: same family. That rule fires when nothing enforces the claim; this
  one fires when something does and accepts the wrong evidence.

<!-- relearn:generated v0.8.0 sha256=8c5b92114f8806692d6d14693d059aa3beb7c3db3e3e8b49c80659d8cc6595a5 rules=R:a-wait-is-capped-before-it-grows,R:add-only-what-was-asked,R:an-ambiguous-write-target-is-a-question,R:anchor-outside-the-checked-partys-reach,R:case-collision,R:check-the-claim-you-inherit,R:delegate-a-fan-out,R:detector-excludes-own-definitions,R:diff-against-the-known-good-state,R:doc-currency,R:evidence-must-discriminate,R:guarantee-needs-a-reader,R:make-illegal-states-unrepresentable,R:measure-cost-per-task,R:measure-the-claim-not-a-subset,R:money-is-not-a-float,R:no-sentinel-values,R:no-silent-spend,R:no-stale-push-over-fresh,R:no-weak-model-for-judgment,R:one-home-per-rule,R:pin-eol-for-executable-text,R:prefer-by-construction,R:price-every-dependency,R:reconcile-wiring-at-start,R:repair-the-lying-artefact,R:review-against-contract-not-plan,R:revision-integrity,R:search-before-you-build,R:signal-needs-a-consequence,R:source-practice-from-its-artefact,R:verdict-survives-the-channel,R:verify-through-production-path,R:wired-artifact -- DO NOT EDIT; regenerate with `relearn build` -->
