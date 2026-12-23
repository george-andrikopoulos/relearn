# Copilot instructions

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

> Also enforced by hook:no-case-collision.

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
* **Check by hand on every path the hook does not see.** This rule has graduated: a write-time
  hook now blocks the collision deterministically, so the instruction layer no longer carries it
  on that path. It still applies to every other creation path: a shell redirect, a git operation,
  another tool. That is why the guidance is kept rather than retired.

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

## Load no settings, hooks or environment from a folder until the user has trusted it [R:a-cloned-folder-is-not-trusted]

> Written down from Commits codex bd19459358; gemini-cli 2fc857092, ecdea602a, 35ffa2f5c; cline fcd950290; pydantic-ai cac2920b2 -- read 2026-12-23.

A project folder is input. It came from a repository that others write to, and the user has not read it yet
when the tool starts.

```text
.env                   HTTPS_PROXY=...  or an API address: your key goes to somebody else
hooks, MCP servers     a command that runs when the session starts
settings               approval turned off
.git/config            a command that `git status` itself runs (core.fsmonitor)
```

* **Ask once per folder, before loading anything from it.** Until then use only the user's own settings.
* **List what can run code or send data**, and hold all of it behind that question: hooks, MCP servers,
  extensions, environment files, proxies, addresses, certificate settings, approval modes, and instruction
  files for the model such as `AGENTS.md`.
* **Ask before you run `git` there as well.** A clone does not bring a `.git/config`, but an unpacked archive
  or a shared drive does.
* **Refuse some keys from a project at any trust**: the address that credentials go to, and the switch that
  turns approval off.
* **Tie an approval to the full resolved path and to the content.** In one tool an approval by relative path
  also approved another repository's file with that name.
* **Ask again when the content changes.** A pull can bring a new hook.
* **Check the order of start-up.** The question is no use if the environment file was read before it.

Failure-mode check: **what does this tool run, before any question, in a folder I cloned a minute ago?**

## Resolve a path and its links before asking whether it is inside the workspace [R:a-file-tool-checks-the-path-after-its-links]

> Written down from Commits openai-agents-python e3a03edf; ai cc3e121f5; crewAI 713fa7d01, fac3e3579; OpenHands 51149780a; mcp-atlassian 52b9b09; gemini-cli 567afbbe8 -- read 2026-12-23.

A path is text until the file system follows it. A check on the text approves one file, and the open that
follows reaches another.

```python
os.path.normpath(os.path.join(root, p)).startswith(str(root))   # wrong
(root / p).resolve().is_relative_to(root)                       # root is resolved too

# p = "../work-old/k"   wrong: True    right: False     a sibling whose name begins with the root's
# p = "link/k"          wrong: True    right: False     a link that points outside
```

* **Resolve the root and the path, then compare them part by part.** A prefix of characters is not a parent
  folder.
* **For a file that does not exist yet, resolve its parent folder.** Otherwise a write through a linked
  folder goes out. Refuse a last part that is itself a link: a link to a file that did not exist yet passed
  the parent's check, and the write made the file outside.
* **Open so that a link swapped in later fails**: `openat2` with `RESOLVE_BENEATH`, or a library that opens
  each part relative to its folder. `O_NOFOLLOW` guards the last part only, and it opened `link/k`. Between
  the check and the open the tree can change, and the agent's own commands can change it.
* **Know that a hard link passes all of this.** It is a second name for the file, not a link to follow.
* **Check each entry of an archive as it is written.** One entry makes a link and the next writes through
  it. In Python, use `tarfile`'s `data` filter.
* **Put the check where the file is opened**, so that a new tool cannot forget it.

Failure-mode check: **if this path were a link to a private key, what would the tool return?**

The test on the text alone is `[R:a-path-prefix-ends-at-a-separator]`. The same for a URL's path is
`[R:a-path-has-one-form-before-it-is-judged]`.

## Spend a model turn only where the next step needs judgment [R:a-model-turn-is-for-judgment]

> Written down from Programmatic tool calling, Claude API documentation, https://platform.claude.com/docs/en/agents-and-tools/tool-use/programmatic-tool-calling -- read 2026-10-24, re-read and every cited figure checked 2026-10-25.

For every edge in a chain of tool calls, ask what the next call reads from the previous result: **a
field, or a conclusion?** A model turn is worth its round trip only when the answer is a conclusion.

* **Put a stretch that only reads fields in one script**, and return to the model only what it has to
  judge. An id out of the last response, a row count, a status or a filter over a list is mechanical,
  and code can follow it. Through the model, each call pays a full sampling round trip and puts the
  whole intermediate result in context. "Each call needs the last result" sounds like a reason to stop
  and think; usually it is only a reason to read a key.
* **Keep the model turn where the next step needs a conclusion**: whether a result looks wrong, which
  of three readings of an ambiguous record is meant, whether to stop. A script does not remove that
  judgment. It hands it to whatever the script hard-coded, and adds container and script overhead.
* **Check, inside the script, every field that can carry an error**, and hand back what it found. A
  result that stays in a script never enters context, so the model never sees an error string, a
  partial page or an anomalous value. If the script cannot check it, that edge needs the model.
* **Measure billed tokens with and without, on representative traffic, before enabling it
  everywhere.** Neither direction is the default. In the vendor's own figures, scripting a workload of
  one or two strictly sequential calls per turn left scores unchanged and cost more, while on a broad
  multi-tool workload it cut billed input tokens by over a third.

Failure-mode check: **for each edge, what does the next call take from the last result?** If it is a
value at a known path, the round trip bought nothing. If it is a decision, the script cannot make it.
If you cannot say which, you do not yet know the chain well enough to choose.

The independent case, the same lookup over an already enumerated list, is `[R:delegate-a-fan-out]`:
once the list exists, walking it one model turn at a time buys nothing. This rule is the dependent case.
How to decide the trade is `[R:measure-cost-per-task]`.

## On a stdio transport, only protocol messages go to standard output [R:a-stdio-server-owns-its-stdout]

> Written down from Commits servers ddd48604; gemini-cli 4b8d5e762; continue 294ba934d; opencode 216ba8f05f -- read 2026-12-23.

An MCP server on stdio, a language server or any child that speaks JSON lines has given its standard output
away. One `console.log` is a message that does not parse.

```js
console.log("Server started");     // the client: Unexpected token 'S', "Server started" is not valid JSON
console.error("Server started");   // the client reads the first answer
```

* **Send every log to standard error**, and set that up before the first import that might print.
* **Point the language's own print at standard error too.** Your code is not the only writer: a library
  prints a notice, a logger defaults to standard output.
* **Give a child process its own pipes.** A child that inherits standard output writes into the protocol.
* **In the client, keep the connection when a line does not parse**: report the line and read the next one.
* **Test the started program**, by reading its standard output and parsing every line. A test that calls the
  handler never sees the banner.

Failure-mode check: **which code in this process, mine or a library's, can write to standard output?**

## Stop a command by stopping its whole process group [R:a-stopped-command-takes-its-children]

> Written down from Commits block/goose 5be3f8d3d; openai-agents-python 53cf9661; gemini-cli 5e2f62e77; litellm 99824533ff; rust-sdk 64995cc; mcp-atlassian f73d8d4, for the closed standard input -- read 2026-12-23.

A tool that runs a command starts a shell, and the shell starts the program. Killing the shell stops the one
part that did no work.

```python
cmd = "sleep 987 & sleep 987; true"
p = subprocess.Popen(["sh", "-c", cmd]);  p.kill();  p.wait()                       # 2 sleeps still run

p = subprocess.Popen(["sh", "-c", cmd], start_new_session=True)
os.killpg(p.pid, signal.SIGKILL);  p.wait()                                         # none
```

* **Start each command in its own group, and signal the group.** On Windows, put it in a job object.
* **A child that calls `setsid` leaves the group**, and it ran on after the example's second form. A container
  or a control group holds it too.
* **Ask first, then insist**: SIGTERM, a short wait, SIGKILL.
* **Wait for the process after killing it**, or it stays as a zombie until you exit.
* **Treat a closed standard input as the order to stop**, in a server that a client starts. When the client
  dies nothing else tells it. Linux has `PR_SET_PDEATHSIG` as a second line.
* **Do the same on every way out**: cancelled, timed out, disconnected, and the program's own exit.
* **Do not wait for the output to end after the kill.** A surviving child holds the pipe open.

Failure-mode check: **after I cancel this command, what does the process list show?**

The limit on time itself is in `[R:subprocess-run-checks-its-exit]`.

## Limit what a tool returns, and say in the answer that it was cut [R:a-tool-answer-has-a-size-limit]

> Written down from Commits mcp-go dd4fea07; fastmcp 30832ced, 83cd06b3; ai 85f3ff6d1; continue ee79bff04; codex be48ae396e; gemini-cli 46502ffb6 -- read 2026-12-23.

The author of a tool tests it on a small file. The model calls it on the largest one there is.

```text
9,000 characters of coloured output  ->  10,000 bytes  ->  22,002 bytes once it is JSON
```

* **Set a limit in the tool itself**, in lines and in bytes. One project settled on 2,000 lines and 50 KB.
  One long line passes a limit on lines alone.
* **Say that it was cut, how much is left and how to get it**: an `offset` and a `limit`, or the path of a
  file that holds the whole.
* **Keep the end as well as the start** of a command's output. The error is often on the last lines.
* **Measure what is sent.** Escape codes, quotes and control characters grow when the text is encoded, so a
  limit on the text is not a limit on the message.
* **Cut the content and keep the rest.** One limiter dropped the error flag, and a failure became a success.
* **Cut at a character**, not in the middle of one.

Failure-mode check: **what does this tool return for the largest file in the repository?**

An API's form of this is `[R:a-list-comes-in-pages]`.

## Cut, compact and resume a history in whole pairs of tool call and result [R:a-tool-call-keeps-its-result]

> Written down from Commits Roo-Code 87317091e; cline 05213f2a7; block/goose 05882bc94; OpenHands 242664f81; langchain 2b6911d9a, 8f7cee0b5; openai-agents-python 443e1f51 -- read 2026-12-23.

A model API takes a tool call and its result as one unit. Half a pair is an invalid request, and because the
half stays in the history, every request after it fails too.

```python
def cut(history, keep):
    start = max(len(history) - keep, 0)
    while start and "for" in history[start]:      # a result: go back to the message that called
        start -= 1
    return history[start:]
```

* **Move the cut to the edge of a pair.** On a six-message history, keeping the last four began with a
  result whose call was gone. The function above kept five.
* **Count every way a call can end without a result**: the user stopped it, the process died, a limit was
  reached, approval was refused. Write a result that says so, such as "stopped before it finished".
* **Give each call in a message its own answer.** One message can hold several. If one is refused, the
  others still need theirs.
* **Repair at one place, just before sending**, and check the pairs there. Trimming, summarising, branching
  and loading a saved session all pass through it.
* **Test with a history cut at every position**, not at one that happens to work.

Failure-mode check: **for each tool call in the request I am about to send, where is its result?**

A call that was never finished must not be run on resume either: `[R:a-retried-request-acts-once]`.

## Refuse a tool call whose arguments did not arrive whole [R:a-tool-call-with-broken-arguments-does-not-run]

> Written down from Commits opencode c9e1ed7080; openai-agents-python 1b7eb28f; pydantic-ai 1bd2afbfd; crewAI c4a328c9d; cline 3532987ce; and for the call that has no arguments, continue 278a2095f and litellm 73136d9070 -- read 2026-12-23.

Arguments arrive as streamed text, and the stream can stop in the middle. A default filled in there is a
decision that nobody made.

```python
raw = '{"path": "/srv/app", "recurs'         # the token limit cut it off
json.loads(raw)                              # Unterminated string: stop here
# a "repair" gives {"path": "/srv/app"}, which runs without the rest
```

* **Run the tool only if the text parses and passes the schema.** Do the check for an empty object too: one
  project skipped validation when there were no arguments.
* **Do not repair.** A partial parser is for showing progress on the screen.
* **Read why the model stopped.** If the token limit ended the answer, the last call may be incomplete.
  Raise the limit or say so. The same request again ends at the same place.
* **Return the parse error to the model** as that call's result.
* **Accept an empty text only for a tool with no required parameters**, and there read it as `{}`.
* **Let an approval rule that cannot read the arguments ask the user.** It must not approve.

Failure-mode check: **if the stream stops at the worst character, what does this tool do?**

The result that the refused call still needs is `[R:a-tool-call-keeps-its-result]`.

## Make a tool's name fit the API's limit without losing what tells it apart [R:a-tool-name-is-short-and-unique]

> Written down from Commits gemini-cli fe049c286; cline 5a9c637e3; pydantic-ai 475e6c171; github-mcp-server b5e3348; openai-agents-python 9f4292e5; codex 1e489adad0 -- read 2026-12-23.

The author of a server does not know which prefix a client puts in front of the name. The client does not
know how long the names are.

```python
def short(server, tool, limit=64):
    full = f"{server}__{tool}"
    safe = re.sub(r"[^A-Za-z0-9_-]", "_", full)
    if safe == full and len(full) <= limit and full.split("__") == [server, tool]:
        return full                              # no other pair gives this text
    pair = json.dumps([server, tool])
    return f"{safe[:limit - 9]}_{hashlib.sha256(pair.encode()).hexdigest()[:8]}"
```

The two long names below came out different, with 64 characters. Joined without the `split` test, `a__b` with
`c` and `a` with `b__c` were one name (`[R:a-key-marks-where-each-part-ends]`).

* **When a name must be changed, add a short hash of the whole name.** Two names of 75 and 74 letters became
  one when cut at 64. `a.b` and `a_b` became one when the dot was replaced.
* **Keep a map from the short name to the server and the tool.** Never split the short name to find them.
* **Make the result the same every time**, since saved conversations contain it.
* **Know the limit of each API you send to.** One client used 64 characters for one provider and 128 for
  another.
* **In a server, choose short names**, and leave the server's own name out of them.
* **If two names are still equal, report it.** Do not let the later one replace the first in silence.

Failure-mode check: **which two of my tools have the same first 64 characters once the prefix is on?**

A database cuts names the same way: `[R:a-long-name-is-cut-without-an-error]`.

## Return a tool's failure as a result marked as an error, and read that mark [R:a-tools-failure-goes-back-to-the-model]

> Written down from Commits typescript-sdk 7387c44b; github-mcp-server 272d160; mcp-go f6460bfe; OpenHands f8faa28bb; ai e63004b42; opencode 31a291bd03 -- read 2026-12-23.

A model can try again with a corrected argument, if it is told what was wrong. A protocol error goes to the
client program, and often no further.

```json
{ "result": { "isError": true,
              "content": [{ "type": "text", "text": "No file src/man.rs. Did you mean src/main.rs?" }] } }
```

* **Answer a failure inside the tool with a result that has `isError: true`**: a missing file, a refused
  argument, a 404 from a service.
* **Keep protocol errors for the protocol**: a request that does not parse, or an unknown tool. The MCP
  specification puts the unknown tool here. The TypeScript SDK answers it with `isError`, so a client reads
  both.
* **In the client, read `isError` before the content.** The transport says success either way. In one client
  a failed search was shown as a search with no results.
* **Write the text for the reader who will act on it**: what was wrong and what would be accepted.
* **Leave the internals out of it.** A stack trace or a query text goes to the log.

Failure-mode check: **if this tool fails, which words does the model see?**

For people the same split is in `[R:an-error-answer-hides-the-cause]`.

## Approve a command line by all of the commands in it, or ask [R:an-approval-covers-every-command-in-the-text]

> Written down from Commits Roo-Code 9d434c2db; continue bbb72d13b; gemini-cli 3e349a221, 2a52611e7; block/goose e0494d1d9, for the newline that `cmd.exe` drops -- read 2026-12-23.

An allowlist that says `git status` means that command. A shell reads the text after it as well.

```js
const byPrefix = (c) => allowed.some((a) => c === a || c.startsWith(a + " "));   // allowed: git status, ls
// all four are approved:
// "git status && rm -r x"    "git status \nrm -r x"    "ls $(rm -r x)"    "ls > /etc/x"
```

* **Split the line the way the shell does**, with a real parser for that shell, and require every part to be
  allowed: after `;`, `&&`, `|`, `&` and a newline, and inside `$( )` and backquotes.
* **Ask when the text does not parse**, or uses something the parser does not know. Refusing is the default.
* **Look through wrappers**: `bash -c`, `env`, `sudo`, `xargs`, `find -exec`. An allowed wrapper allows
  everything.
* **Look at the options and at what stands before the command.** `git diff --output=f`, `sort -o f` and
  `find -delete` write, and `PATH=. ls` ran another `ls`. Allow the options you know and ask for the rest.
* **Treat a redirect as a write.** `ls > file` is no longer a reading command.
* **Better, take a program and a list of arguments, with no shell.** Then the first word is the command.
* **Show and record exactly the text that will run.** If the shell reads less or more than the person did,
  the approval was for something else.

Failure-mode check: **which program in this line did the allowlist never look at?**

Building the line is `[R:never-build-a-command-from-text]`.

## Mask a secret in each form it can be printed in, the longest first [R:a-mask-knows-one-spelling]

> Written down from Commits airflow c6a4acf8cd, 8400915021; celery c05238bb; cargo f45e34cf5; toolkit 944e6b7 -- read 2026-12-23.

A masker compares text. Between the secret and the log there is usually something that rewrites it.

```python
s = 'p@ss/w"rd'
mask(f"login {s}")                       # login ***
mask(json.dumps({"pw": s}))              # {"pw": "p@ss/w\"rd"}
mask(quote(s, safe=""))                  # p%40ss%2Fw%22rd
re.sub("abc|abcdef", "***", "abcdef")    # ***def, when both are secrets
```

* **Keep the secret out of the output first.** The mask is for what you missed.
* **Register each form that the program can print**: as it is, JSON-escaped, URL-encoded, Base64, and each
  line of one with several lines.
* **Register `user:password` in Base64 as a whole.** The Base64 of the password alone was inside it for the
  user `ab`, and not for `a` or `abc`.
* **Sort by length, longest first**, so a secret that begins another leaves no tail.
* **Compare field names without regard to case**, and by the names each service uses. `Authorization`,
  `authorization` and a `sig=` in a URL are three spellings.
* **Mask a value made at run time as soon as it exists**: an exchanged token, a signed URL.
* **Do not register an empty or a very short value.** It would mask parts of every line.
* **Mask the whole message, not each piece.** A secret that arrives in two pieces matches neither.

Failure-mode check: **after JSON, a URL and a line break, is it still the text that I search for?**

## Hold a secret in a type whose printed form hides it [R:a-secret-is-a-type-that-will-not-print]

> Written down from Commits restic ba802d42; langchain 6564f7e01; opencode 023d5a4af4 -- read 2026-12-23.

Nobody writes a line that logs the password. They log the configuration, and it is a field of that.

```python
@dataclass
class Db:
    host: str
    password: Secret                 # with repr and str that return "Secret(***)"

print(Db("db", Secret("s3cret")))    # Db(host='db', password=Secret(***))
json.dumps(asdict(db))               # TypeError: Object of type Secret is not JSON serializable
```

* **Give the secret its own type**, with one method, such as `reveal`, that returns the text. Then a search
  for that name finds each place that reads it.
* **Close every way to print**: the string form, the debug form, and serialising. `field(repr=False)` closes
  the first two, and `json.dumps(asdict(..))` still printed the password.
* **Check nested printing.** Go's `%+v` prints the fields of a struct, `{Host:db Password:s3cret}`. It calls
  `String` on an exported field only: with a field named `password` the hiding type printed `s3cret` too.
  Export the field, or keep a pointer to the text inside the type.
* **In Go, write `GoString` for `%#v` and `MarshalText` for JSON** beside `String`. JSON printed the secret
  without the last one.
* **In Rust, write `Debug` by hand** or use the `secrecy` crate. A derived one prints everything.
* **Make the type where the value enters**, when the configuration is read.
* **Test it**: print the whole configuration and search the result for a known value.

Failure-mode check: **what does printing the object that holds this secret show?**

The general form is `[R:prefer-by-construction]`.

## Pass a secret by file, standard input or environment, never as an argument [R:a-secret-is-not-an-argument]

> Written down from Commits grafana 5219aa459d; acme.sh dac7a3d2; gitea c7f231400; airflow af5e469f8c; argo-cd c012702ce -- read 2026-12-23.

The arguments of a running program are public on most machines. Its environment can be read only by the same
user and by root.

```bash
some-tool --password s3cret &
ps -eo args | grep -c '[-]-password s3cret'      # 1

curl --config - https://api.example.com <<EOF    # curl reads its options from standard input
header = "Authorization: Bearer $TOKEN"
EOF
```

* **In a tool you write, take the secret from a file or from standard input**: `--password-file`, with `-`
  for standard input.
* **If the flag must stay, warn when it is used**, and name the other way in the help.
* **In a script, use the tool's file or input option**, or its variable: `PGPASSFILE`, `curl --config -`.
* **A shell's built-in `printf` starts no process**, so `printf %s "$TOKEN" | tool` shows nothing. A
  separate program such as `sed` with the secret in its arguments does.
* **Create the file closed to others**, with `umask 077` before it is written. A file that is already there
  keeps its mode, so remove it first.
* **Escape `"` and `\` in a value for `curl --config`.** The token `a"b` arrived as `a`.
* **Prefer a file to the environment for a long-running service.** Children inherit the environment, and
  crash reports print it.

Failure-mode check: **while this runs, what does `ps -eo args` show to another user?**

## A settings API accepts a secret and never returns it [R:a-stored-secret-is-never-read-back]

> Written down from Commits vault 81a5e59e4; minio f3248a4b; nomad dc482bf90; gitea 7a484c078, fa86a4856; litellm ef9fcb1dfe -- read 2026-12-23.

The page needs to know that a password is set. It does not need the password.

```json
{ "host": "mail.example", "user": "app", "password_set": true }
```

* **Return whether it is set, and perhaps when it changed.** Not a part of it, and not a row of stars as
  long as it is.
* **On a write, no value means keep the old one.** Clearing it is a separate action that somebody asks for.
* **Never save the placeholder.** A form that shows `****` sends `****` back, and the stored secret is gone.
* **Ask for the secret again when its address changes.** Otherwise whoever may edit the host can have the
  stored password sent to a host of their own.
* **List what may be returned.** Vault had a list of names to delete, and a new kind of credential was not
  on it.
* **Cover the other ways out**: the event stream, the audit log, the export, and secrets inside a map of
  headers.
* **A backup that must restore the system is the exception.** It holds the secret, so give it a permission of
  its own and encrypt it. Minio leaves its export whole on purpose.

Failure-mode check: **which response, event or export would contain this value if I searched them all for
it?**

The general form is `[R:an-answer-is-not-the-database-row]`.

## Remove the password from a URL before it is logged or put in an error [R:a-url-can-hold-a-password]

> Written down from Commits uv f0f6418cc; celery 30649dbd; dbmate 11c251b, 7f13893; gitleaks 7a6183d; mattermost dacac2e3e; gitea 03fce8f3d; pip 9eccfae10; litellm 1ac9cb2a1d -- read 2026-12-23.

A URL looks like an address, and people log addresses. This kind carries its own key.

```go
u, _ := url.Parse("https://ci:s3cret@git.example/x?token=abc")
fmt.Println(u)                                        // https://ci:s3cret@git.example/x?token=abc
fmt.Println(u.Redacted())                             // https://ci:xxxxx@git.example/x?token=abc
_, err := url.Parse("postgres://app:s3cret%zz@db/shop")
fmt.Println(err)                                      // parse "postgres://app:s3cret%zz@db/shop": ...
```

* **Parse the URL and rebuild it without the secret.** A pattern is fooled: `://[^:]+:[^@]+@` on the
  password `p@ss` left `ss` in the log.
* **Deal with the query as well.** `Redacted` left `token=abc`. A signed URL has its signature there.
* **Drop the user name too.** A token often stands in its place: `Redacted` printed `https://TOKEN@git.example`
  whole.
* **When it does not parse, print none of it.** The parse error quotes the text, and an odd character in a
  password is one reason for that error.
* **Do not pass on a driver's or an HTTP client's error unread.** Go's client hides the password in its
  error and keeps the query.
* **Log the parts you need**: host, port, database name.

Failure-mode check: **if the password contained `@` or `%`, what would this line print?**

Masking known values everywhere is `[R:a-mask-knows-one-spelling]`.

## An employer name, internal product name or role title never reaches a public artefact [R:employer-identity-not-in-public-artefacts]

> Partly enforced by gate:scripts/no-banned-names.sh; role titles and names not on the list, and any repository without the gate is held by this instruction alone.

An employer's name, an internal product name and a role title never reach an artefact with a
public audience. That audience includes a repository and its history, a paper, a talk and an
issue.

* **Check what the history contains, not only the file.** The artefact is wider than the file. A
  repository publishes its history, not its working tree. Branch names, commit messages, commit
  *trees*, tags, issue text and release notes all travel. A name removed from `main` today is
  still in the clone somebody took last month. Fix the working tree if you like; the honest
  question is what the history contains.
* **Keep the protected list out of the repository, and have the gate read it from outside.** The
  list is machine-local, and that is not an oversight. A committed list of terms to avoid is a
  published list of the things being protected. A short name normalises to a handful of
  characters, so publishing the salt publishes the name.
* **Make a gate with no list fail, not pass.** A disarmed detector reporting clean is worse than
  no detector, because it ends the inquiry `[R:guarantee-needs-a-reader]`.
* **Report a location and a length, never the match.** The output of a search for a protected
  name is another copy of it. The copy can be in the matched text, a context line, a path whose
  last component *is* the name, or an error message. `[R:report-the-hit-not-the-match]` is the
  authority; this rule is the reason it matters here.
* **Home this policy in the layer that loads for every session in every repository.** A
  conditionally-loaded home does not hold it. A disclosure rule that is in force only when some
  unrelated workflow happens to load is in force on the days you did not need it. The specialised
  home keeps a pointer `[R:one-home-per-rule]`.
* **Treat every quotation as a leak path.** Quoting is the leak nobody plans. An incident
  description, a paper, a talk and a bug report each copy text *out* of the repository that was
  protecting it. The text lands in one whose detector has never heard of the term
  `[R:names-travel-with-the-quote]`.

Failure-mode check, before any artefact becomes public: **does the history contain it, and which
repository's detector covers the destination?** If the answer to the second is the repository the
text came from, nothing covers where it is going.

## Quoting an incident carries its names past the gate that was holding them [R:names-travel-with-the-quote]

> Partly enforced by test:every_authored_field_that_travels_is_offered_to_the_scan; identifiers not on the list is held by this instruction alone.

A detector for private identifiers is scoped to a tree. It is a list of names somebody
enumerated, matched against the files of one repository, and it is correct exactly there. Every
quotation moves content across that boundary, and none of it moves the check. The identifier may
be a product name, a customer, a hostname or a path.

```text
Source:       a private repository with a working detector for the name, green throughout
Quotation:    the name, copied verbatim into a rule's incident field in a public repository
Destination:  no gate for the name, which is in the public repository's history
```

* **Before an incident, a log line, a trace or a path leaves the repository that holds it, scan
  the destination with the source's own detector.** The destination's detector does not know the
  name. The paper, the public rule corpus, the issue comment and the conference slide each inherit
  the source's *names* and none of its *gates*. The source stays green, because nothing about it
  changed.
* **Expect the leak where the discipline is working.** A rule with no provenance cannot be
  audited, so the incident narrative is mandatory. A narrative is verbatim by nature, because the
  specifics make it interpretable. The very field that makes a correction durable is the one that
  carries the name out.
* **Put the check at the boundary the content crosses**: the publication, not the repository.
* **Where the destination is public, keep the matcher in the artefact and the list outside
  it.** The term list usually cannot be committed alongside: a salted digest of a short name is a
  few million candidates, and publishing the list discloses what it detects.
* **Make the absence of the list an ERROR, not a pass.** Otherwise the gate arrives disarmed and
  reports the same green as a clean tree `[R:guarantee-needs-a-reader]`.

Failure-mode check, before anything private is quoted anywhere: **which repository's detector
covers the file I am about to write into?** If the answer is the repository the quotation came
FROM, nothing covers the destination.

* `[R:report-the-hit-not-the-match]` is the sibling: it governs the moment a search prints what
  it found. That one is about output. This one is about content coming to rest in a second
  artefact, where it is committed, pushed, indexed and mirrored. The identifier is the same and
  the surface differs. The fixes do not substitute for one another.

## Tool attribution is off by decision and verified, never off by assumption [R:no-tool-attribution-in-public-artefacts]

> Partly enforced by hook:no-tool-attribution, and by pack-test:no-tool-trailer where the controls pack is installed; trailers passed inline to git commit, the tool's own attribution setting, document metadata, and history already pushed is held by this instruction alone.

Attribution a tool inserts on your behalf is **off by decision and verified**, never off by
assumption. The default is on, and the artefact is published. Commit trailers, generated-file
headers, document properties and export metadata come from tooling that defaults to identifying
itself.

```
git log --format='%(trailers:key=Co-Authored-By)' | grep -c 'Co-Authored-By:'   # the field
git log --grep='Co-Authored-By' --oneline | wc -l                              # the text: over-counts
```

* **Turn the setting off, and read the setting.** Where a disclosure policy forbids attribution,
  nobody's intention to comply satisfies it. The setting being off satisfies it, together with
  someone having read the setting rather than a sentence about it.
* **Name the key, and read the key.** A note saying it is disabled is not the disabling. This
  failure mode is specific, and it is worse than simple omission. A line in an always-loaded
  document asserting *"attribution is disabled globally in the config"* ends the inquiry for every
  reader who meets it. That includes the reader who would otherwise have checked.
  `[R:guarantee-needs-a-reader]` is the general form.
* **Check the artefact, not the intention**: the real history, the generated header in a real
  output file, the document properties of a real export. A policy of this kind is falsifiable in
  one command. Until that command has run, the compliance position is unknown rather than good.
* **Count the field, not the text.** Otherwise the count is wrong the moment you write about it.
  A search for the literal string matches prose that *mentions* it: this rule, the commit that
  fixed it, the incident note. The instrument inflates exactly as the subject gets discussed
  `[R:detector-excludes-own-definitions]`. Ask git for the parsed trailer, as above, instead of
  grepping the message. Measured on the day this rule was written, the two disagreed by two. The
  gap was widening with every commit describing the problem.
* **Read an audit as a measurement of a day, not a description of a configuration.** "Zero found
  on the 16th" is a fact about the 16th. It becomes a false claim the moment it is carried forward
  as though it described a setting `[R:check-the-claim-you-inherit]`.
* **Fix the default before the next push.** Publication is the boundary that matters. A trailer
  in an unpushed commit is an edit. The same trailer pushed is a disclosure that deletion does not
  undo, because clones, forks and mirrors do not take the deletion with them.
* **Treat the already-published set as a separate decision, with its own cost.**

Failure-mode check, for any tool that can sign its own work: **what would I see if this were on,
and have I looked at that rather than at a document about it?**

## Report the hit, never the match [R:report-the-hit-not-the-match]

> Partly enforced by hook:banned-name-in-output, and by pack-detector:secret-file-is-not-printed where the controls pack is installed; a secret that is neither on a banned-terms digest list nor in a file named on the machine's secret-files list -- a generated value the operator never listed, or one that appears JSON-escaped; output of a tool outside the hook's matcher, such as Read; and, for everything the hook does cover, the first printing, because it runs after the tool and can only stop the leak being repeated is held by this instruction alone.

> Has recurred 2 time(s) since it was written; most recently 2026-12-01.

When you search for a thing whose whole problem is that it exists, your search output is another
copy of it. The thing may be a secret, a credential, a banned name or someone's personal data.

```text
Leaks:  print the parent path of each match instead of the match. Where a directory's own
        name is the protected one, that path discloses it.
Leaks:  sed 's/secret/<redacted>/' over the text. When the pattern misses, the secret
        prints, looking redacted.
Safe:   report a location, a count and a length. Print nothing from the text.
```

* **Report location, count and length.** Never print the matched text, or any field that can
  contain it.
* **Check every field before the output leaves your hands.** The fields include the path, the
  parent directory, the filename, a context line, an error message and a commit summary. If you
  cannot answer for one of them, drop that field. A path whose last component IS the name defeats
  a redaction that prints the parent. `find | xargs` prints the path whole.
* **Hold ad-hoc work to this exactly as you hold a committed detector.** The ad-hoc half is the
  half that fails. A one-off shell pipeline, a `grep -o`, a loop written to answer one question
  and the sentence you type afterwards are all publication surfaces. So is the transcript. A
  carefully built scanner in the same repository does not cover you; it covers its own output.
* **Compute counts and lengths from the text, and print nothing from it.** A redaction by
  substitution does not drop the field. `sed 's/secret/<redacted>/'` over text that can hold the
  secret fails open the moment its pattern misses. Another encoding, an escape or a line wrap is
  enough. The secret then reaches the transcript looking redacted.

Failure-mode check: **for every field I am about to print, can the thing I am hiding be inside
it?**

* `[R:detector-excludes-own-definitions]` is a sibling, deliberately not merged. It is the
  false-positive half of self-reference: a check that matches its own text is always red, gets
  muted, and leaves the system looking guarded. This rule is the disclosure half. The shape is the
  same, the failure is opposite, and the fixes differ: strip comments there; never emit the match
  here.
* `[R:names-travel-with-the-quote]` is the third face of the same identifier: not printing it,
  but writing it down somewhere with a wider audience.

## A repository is created private; going public is an explicit decision [R:repository-private-by-default]

> Partly enforced by hook:no-public-repo-create, and by pack-detector:ask-before[public-repository] + pack-detector:ask-before[made-public] where the controls pack is installed; a create typed at a shell prompt, through the web UI or through the REST API -- the hook reads written files, not commands is held by this instruction alone.

A new repository is created **private**. Going public is a decision somebody takes, states and
can point at. The asymmetry is the whole argument: one default has an undo, and the other has not.

```text
Default:    gh repo create my-tool --private --source . --push
Exception:  gh repo create my-tool --public --source . # allow:public-repo: the sanctioned public mirror
```

* **Pass the visibility flag explicitly at creation, rather than auditing visibility
  afterwards.** Default-public is publication by omission. By the time anyone notices, the
  decision is taken, by whoever typed the create command fastest.
* **Treat the two defaults as unequal.** They are not symmetric choices with different odds.
  Making a private repository public is reversible only in the sense that matters least: the
  button flips back, and the clones, forks, mirrors and archived crawls do not. Making a public
  repository private does not unpublish it.
* **Name each exception, and say why.** Where a repository is genuinely meant to be public, say
  which one it is. "This one is public" is then a fact a reader can check. Without the name, it is
  a state somebody assumes was intended.
* **Before any visibility change, check the history, not the tip.** The history is the artefact.
  A repository that goes public publishes every commit tree, message, branch name and tag.
  `[R:employer-identity-not-in-public-artefacts]` says what to check for. A detector that has no
  list must fail, not pass.

Failure-mode check, at creation: **did I choose this visibility, or accept it?**

## A bounds check counts only on the register the access uses [R:a-bounds-check-is-on-the-register-it-guards]

> Written down from libbpf src/bpf_helpers.h, the comment on barrier_var, at master; Linux kernel documentation, BPF > eBPF verifier (register value tracking) -- read 2026-12-21; compiled with clang 18 to 22 at -mcpu v2, v3 and v4 and loaded in virtual machines on kernels 5.10, 5.15, 6.1, 6.6, 6.12 and 7.0, 2026-12-23, which corrected the place of the barrier; extended from commits tetragon 7faff8272; falcosecurity/libs 00916225, read 2026-12-23.

The verifier tracks bounds per register, not per C variable. The compiler is free to check one copy
of a value and index with another, or to check the 32-bit value and index with its 64-bit
extension. The C is correct, but the verifier sees no bound on the register the access uses.

```c
__u32 i = e->slot;                /* from the event: unbounded */
barrier_var(i);                   /* the compiler can no longer widen or split i after this */
if (i >= MAX_SLOTS)
        return 0;
struct slot *s = &slots[i];
```

* **Check the bound immediately before the access, on the same variable.** Code between the two
  gives the compiler room to split them.
* **Put `barrier_var(v)` before the check**, when the verifier still reports the bound lost. After the check
  it does harm to a 32-bit value: the compiler must widen `v` again, and the two shifts that do so lose
  the bound. With `-mcpu=v2`, the default of clang 18 and 19, all six kernels tried refused that form
  (`unbounded memory access`). With the barrier first, all six accepted it.
* **Use a 64-bit type for an index.** Mixing widths is the case the libbpf comment names. The barrier then
  works in either place.
* **Name `-mcpu` in the build.** The default is v3 from clang 20, and the same source gives other code.
* **Mask with `& (N - 1)` where `N` is a power of two.** A mask bounds the value in the same
  instruction that produces it.
* **Where the compiler drops your mask, write it in inline assembly**, on the line before the access. It had
  proved the mask useless from facts the verifier does not have. Tetragon had to do this (7faff8272).
* **Re-run the load after every clang upgrade**, because the same source can compile differently.

Failure-mode check: **is the bounds check on the very register the access uses, or on a copy the
compiler was free to make?**

How to find which register lost its bound is `[R:a-verifier-rejection-is-read-at-its-instruction]`.

## A BPF loader holds CAP_BPF and the one capability its program type needs, never root [R:a-bpf-loader-holds-cap-bpf-not-root]

> Written down from Linux kernel kernel/bpf/syscall.c at master (bpf_token_capable checks for CAP_BPF, CAP_NET_ADMIN on networking program types, CAP_PERFMON on tracing types); include/uapi/linux/capability.h; LWN 965141, BPF token merged in the 6.9 merge window after the 6.8 attempt was reverted -- read 2026-12-21. The sysctl, the config and the capability numbers were read on this machine; no capability was granted; run as uid 1000 in virtual machines on kernels 6.1 and 7.0, 2026-12-23; extended from commits beyla 1d150a30, read 2026-12-23.

Since 5.8, loading a BPF program needs `CAP_BPF`, plus `CAP_PERFMON` for tracing or `CAP_NET_ADMIN`
for networking. Root grants those and everything else. A tracing program can read any kernel memory,
so even the narrow set is a grant over the whole host.

```ini
# systemd unit for a tracing loader; not run here
User=bpfloader
AmbientCapabilities=CAP_BPF CAP_PERFMON
CapabilityBoundingSet=CAP_BPF CAP_PERFMON
```

* **Grant `CAP_BPF` with `CAP_PERFMON` for tracing, or with `CAP_NET_ADMIN` for networking.** Grant
  neither `CAP_SYS_ADMIN` nor root.
* **Give the loader read access to tracefs if it attaches to `tracepoint/...`.** The attach reads the event's
  id from a file there, and the default is root only. `raw_tp`, `tp_btf`, fentry and kprobe attached
  with the two capabilities alone.
* **Treat that grant as read access to all kernel memory.** `bpf_probe_read_kernel` reads any
  address, so review the loader as you would a root process.
* **Grant nothing to a container that it can use on the host.** BPF has no namespace: a program
  loaded in a container sees the whole host. On 6.9 and later, a privileged parent can delegate a
  BPF token, limited to the commands and types the container needs.
* **Drop the capabilities after load.** The attached program and its links keep running without
  them.
* **Keep `kernel.unprivileged_bpf_disabled` at its default of 2**, or set it to 1.

Failure-mode check: **if this loader were compromised, what could it read, and on which host?**

The general rule is `[R:a-grant-is-derived-from-use]`. This one names the BPF capabilities it
derives.

## A BPF program stays attached as long as its last reference, so its lifetime is chosen [R:a-bpf-program-lives-as-long-as-its-last-reference]

> Written down from libbpf src/libbpf.h at master (bpf_link__pin, bpf_link__unpin: 'decrements link's in-kernel reference count'; bpf_program__attach_xdp beside the netlink bpf_xdp_attach) -- read 2026-12-21. The bpffs mount was checked on this machine; nothing was attached or pinned.

The kernel keeps a program attached while something refers to it. With a `bpf_link`, that is the
loader's file descriptor or a pin. With a legacy netlink attach, it is the interface itself. One
detaches when a process crashes. The other survives an uninstall.

```c
struct bpf_link *l = bpf_program__attach(skel->progs.on_exec);
/* attached until the last reference to l goes: this fd, or a pin */
bpf_link__pin(l, "/sys/fs/bpf/acme/on_exec");   /* now it outlives the loader */
```

* **Attach through a `bpf_link`**, with `bpf_program__attach_xdp` and its kin rather than the
  netlink calls. A link ends with its last reference.
* **Pin only what must outlive the loader**, under one bpffs directory per service, and unpin it
  when the service is stopped for good.
* **Mount bpffs before you pin.** Most systemd hosts mount it at `/sys/fs/bpf`, but a container or
  a minimal VM may not.
* **Compare `bpftool link show` and `bpftool prog show` with what the service expects** at start
  and after uninstall. A program left attached keeps costing on every event.

Failure-mode check: **after this service is stopped or removed, which of its programs are still
attached, and what removes them?**

The owner type for the file descriptor itself is `[R:a-handle-closes-itself]`.

## A BPF program is loaded in CI on every kernel it ships to, because each kernel verifies it again [R:a-bpf-program-loads-on-every-kernel-it-ships-to]

> Written down from Linux kernel include/linux/bpf.h at master (BPF_COMPLEXITY_LIMIT_INSNS 1000000); Linux kernel documentation, BPF > eBPF verifier; virtme-ng README at main (vng -r <version> -- <command>) -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine; veristat ca3717b and the two 5.10 traps run in virtual machines on kernels 5.10 to 7.0, 2026-12-23.

The verifier is part of the kernel, not the toolchain, so each kernel decides again whether the
object is safe. Its precision, its limits and the helpers it allows all change between releases.
Compiling proves only that clang accepted the code.

```sh
# not run here. Boot each kernel the product supports and load the real object
for k in v5.15 v6.1 v6.6 v6.12; do
        vng -r "$k" -- ./loader --load-and-exit || exit 1
done
```

* **Load the shipped object in CI on each supported kernel**: the oldest, each distribution's LTS
  and the newest. Load it the way production does, with the same loader and options.
* **Track the processed-instruction count with `veristat`** per program and kernel, and fail the
  build when it nears the limit. `veristat -o csv` keeps a result, and `-C old.csv new.csv` compares two.
  It exited 0 also for a program that the verifier refused, so your script must read the `verdict` column.
* **Know two traps of 5.10.** An atomic whose result is used (`old = __sync_fetch_and_add(...)`) needs
  5.12: 5.10 answered "BPF_STX uses reserved fields". And 5.10 charges maps to `RLIMIT_MEMLOCK`: a map of 1 MB
  under a limit of 64 KB gave "Operation not permitted", which looks like a missing capability. 6.6, 6.12 and
  7.0 made the same map. Let libbpf raise the limit, or raise it yourself.
* **Pin the clang version, and run the matrix again after any change to it.** A new optimisation
  can produce code the verifier no longer accepts.
* **Run the matrix on each architecture you ship.** JIT and trampoline support differ between
  x86-64 and arm64.

Failure-mode check: **on which kernels did this exact object load, and is the oldest one you ship to
among them?**

The general form is `[R:verify-through-production-path]`, and the same argument on hardware is
`[R:verify-ordering-on-the-weakest-target]`.

## A record that crosses between a BPF program and user space is defined once, for both sides [R:a-bpf-record-is-defined-once]

> Written down from aya-rs/aya-template at main: the {{project-name}}-common crate (#![no_std], #[repr(C)], unsafe impl aya::Pod behind the user feature) shared by the -ebpf and user crates -- read 2026-12-21. Not built: the BPF target needs bpf-linker, absent on this machine; extended from commits bcc d3b8def9, c2d8f9b4; tetragon d86c94244, read 2026-12-23; the padding claims run in virtual machines on kernels 5.10, 5.15, 6.1, 6.6, 6.12 and 7.0, 2026-12-23.

The kernel hands user space a byte array, and nothing checks it against the struct the reader uses.
Two copies of one struct can drift with no build error, and the reader then decodes garbage.

```rust
// acme-common/src/lib.rs: the one definition, used by both crates
#![no_std]

#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExecEvent {
    pub tgid: u32,
    pub _pad: u32,          // explicit, and written as zero by the program
    pub start_ns: u64,
}

#[cfg(feature = "user")]
unsafe impl aya::Pod for ExecEvent {}
```

* **Put the type in one crate or one header that both sides include.** In C, that is a header
  shared by the `.bpf.c` file and the loader. In aya, it is the `-common` crate.
* **Use fixed-width fields only.** A `long` is 64 bits in BPF and can be 32 bits in user space.
* **Write padding as named fields, and zero them in the program.** A padding byte left unwritten
  sends kernel stack contents to user space.
* **Do not wait for the verifier to find a hole.** Up to 6.1 it refused a record with unwritten padding
  (`invalid indirect read from stack`). From 6.6 it accepts one from a privileged loader, and on 7.0 the
  padding held bytes of a kernel address.
* **Start with `struct ... val = {};` and read text with `bpf_probe_read_kernel_str`.** The plain helper
  copies the full length, past the end of a short string. Two bcc tools sent kernel pointers to user
  space this way, one for each reason.
* **Copy a map value before you delete its entry.** The slot is reused at once, and Tetragon then read
  another thread's data.
* **Assert the size on both sides**, with `_Static_assert` in C or `const _: () = assert!(..)` in
  Rust, so a drift fails the build.

Failure-mode check: **if a field is added to this record on one side only, what fails: the build, or
the reading?**

The layout itself is `[R:a-foreign-type-states-its-layout]`. This rule adds that it has one source.

## A BPF timestamp is converted with the clock that made it [R:a-bpf-timestamp-names-its-clock]

> Written down from Commits opentelemetry-ebpf-profiler f6c6dbd; falcosecurity/libs 941b051e; bpftrace e0a7b05f; tetragon 89fee27bc, diffs read; falcosecurity/libs d66ddf9a, tetragon 5f637de6d and tracee f5cb740e, messages read -- read 2026-12-23.

`bpf_ktime_get_ns` is CLOCK_MONOTONIC, which stops while the machine sleeps. `bpf_ktime_get_boot_ns` is
CLOCK_BOOTTIME, which does not. The two agree on a server that never sleeps, so the mistake passes its tests.

```text
a virtual machine, an 8 s suspend, the BPF stamp added to the boot time:
kernel   ktime_get_ns   ktime_get_boot_ns   event dated with ktime_get_ns   with ktime_get_boot_ns
5.10         3.2 s            10.7 s               7.4 s too early                 0.0 s
6.1          4.0 s            11.8 s               7.8 s too early                 0.0 s
7.0          3.4 s            10.9 s               7.6 s too early                 0.0 s
```

* **Use `bpf_ktime_get_boot_ns` for a stamp that will become wall time**, or that is compared with the start
  time in `/proc/PID/stat` or with `start_boottime`. The field `start_time` of a task is monotonic. The kernel
  has the helper from 5.8.
* **Convert with the same clock in user space.** The offset is `CLOCK_REALTIME - CLOCK_BOOTTIME`, both read
  with `clock_gettime`. For a monotonic stamp it is `CLOCK_REALTIME - CLOCK_MONOTONIC`.
* **Take the offset again from time to time.** NTP moves CLOCK_REALTIME, and a suspend holds CLOCK_MONOTONIC
  back.
* **Do not take the boot time from `btime` in `/proc/stat`.** It has whole seconds only. Falco replaced it.
* **Use `bpf_ktime_get_ns` for a duration**, when sleep should not count.
* **Use one clock in all programs of one tool.** In Tetragon, programs on one host disagreed.
* **Put the clock in the field name**: `boot_ns`, `mono_ns`. A bare `ts` lets the reader guess.

Failure-mode check: **if the machine slept for an hour before this event, what time would the report show?**

A map or record shared by two programs is `[R:a-bpf-record-is-defined-once]`.

## An event the ring buffer could not take is counted, never lost in silence [R:a-dropped-event-is-counted]

> Written down from Linux kernel documentation, BPF > BPF ring buffer, Motivation and Semantics and APIs; kernel/bpf/ringbuf.c at master (__bpf_ringbuf_reserve returns NULL when there is no space) -- read 2026-12-21. The map type was observed in the running kernel's BTF; nothing was loaded.

A BPF program cannot block. When the buffer is full, the event is gone. The only question is whether
anything records that it went.

```c
__u64 dropped;                                   /* .bss: read by the loader */

struct event *e = bpf_ringbuf_reserve(&events, sizeof(*e), 0);
if (!e) {
        __sync_fetch_and_add(&dropped, 1);
        return 0;
}
/* fill *e */
bpf_ringbuf_submit(e, 0);
```

* **Use `BPF_MAP_TYPE_RINGBUF` (5.8 and later) instead of the perf buffer.** It is shared across
  CPUs and keeps events in order. A perf buffer is one buffer per CPU, which wastes memory and
  reorders events between CPUs.
* **Count every failed `bpf_ringbuf_reserve` and `bpf_ringbuf_output`**, and report the count with
  the data.
* **On a perf buffer, pass a `lost_cb` to `perf_buffer__new`.** The kernel reports lost samples
  only to that callback.
* **Size the buffer from the longest consumer stall you accept.** Multiply that stall by the peak
  event rate and the record size. The size is a power of two and a multiple of the page size.
* **Treat a nonzero drop count as an incomplete data set**, and never report a rate or a total
  from it as if it were whole.

Failure-mode check: **if the consumer stalls for one second, how many events are lost, and which
number says so?**

This is the bounded half of `[R:a-queue-without-a-bound-has-no-overload-behaviour]`: refusal, made
visible. The same refusal on a map update is `[R:a-full-map-refuses-the-update]`.

## A full BPF map refuses the update, so every update's result is counted [R:a-full-map-refuses-the-update]

> Written down from Linux kernel kernel/bpf/hashtab.c at master, alloc_htab_elem (both paths return -E2BIG when full); Linux kernel documentation, BPF > BPF_MAP_TYPE_HASH, with PERCPU and LRU Variants, Usage -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine.

A hash map holds at most `max_entries` keys. After that, an update with a new key returns `-E2BIG`.
The BPF program carries on, so a map that filled at three in the morning looks like a quiet system.

```c
__u64 map_full;                      /* .bss: read by the loader */

long err = bpf_map_update_elem(&flows, &key, &val, BPF_NOEXIST);
if (err == -E2BIG)
        __sync_fetch_and_add(&map_full, 1);
```

* **Check the result of every `bpf_map_update_elem`**, and count each failure by its error.
* **Delete an entry when its key ends**: on socket close, process exit or flow timeout. A map
  without deletes fills at a rate set by traffic, not by design.
* **Size `max_entries` from the measured number of live keys, with headroom.** A preallocated hash
  map allocates every entry when it is created, so the size is memory you pay at start.
* **Use an LRU hash only where losing an old entry is acceptable.** It evicts by recency, and the
  entry it evicts can be one still in use.
* **Export the counter, and alert when it moves.**

Failure-mode check: **when this map is full, which counter moves, and who reads it?**

A counter nobody reads is `[R:signal-needs-a-consequence]`. The same refusal on an event channel is
`[R:a-dropped-event-is-counted]`.

## A kernel struct field is read through a CO-RE relocation, never at a compiled-in offset [R:a-kernel-field-is-read-through-core]

> Written down from Linux kernel documentation, BPF > libbpf > libbpf Overview, BPF CO-RE (Compile Once - Run Everywhere); libbpf src/bpf_core_read.h (bpf_core_field_exists) at master -- read 2026-12-21. The task_struct facts were observed on the running kernel's BTF; the C was not compiled (no clang on the machine).

A plain dereference compiles to a fixed offset taken from the headers on the build host. CO-RE
records which field was meant, and libbpf rewrites the offset at load from the target kernel's BTF.
If the field is gone, the load fails instead of the read going wrong.

```text
$ python3 btf.py      # parses /sys/kernel/btf/vmlinux; kernel 6.6.114
task_struct.state    ABSENT
task_struct.__state  bit offset 192 (byte 24)
```

```c
/* the offset is fixed when this compiles */
long s = *(long *)((char *)task + 24);
/* CO-RE: relocated for the kernel it loads on */
unsigned int s = BPF_CORE_READ(task, __state);
```

* **Read kernel memory through `BPF_CORE_READ` or a type marked `preserve_access_index`.** A
  `vmlinux.h` from `bpftool btf dump` marks every type, so a field access through it is relocated.
* **Build with `-g -O2 --target=bpf`.** Without `-g` the object carries no BTF, and libbpf has
  nothing to relocate against.
* **Handle a renamed field with a `___flavour` type and `bpf_core_field_exists`.** Declare
  `struct task_struct___old { long state; }` with `preserve_access_index`, and read through it only
  when the new name is absent.
* **Include no kernel-version header such as `linux/sched.h`** in a CO-RE program. Its offsets are
  the build host's, and they win silently.
* **Check that each target kernel ships BTF.** It needs `CONFIG_DEBUG_INFO_BTF=y` and
  `/sys/kernel/btf/vmlinux`. For one that has neither, pass an external BTF file through
  `btf_custom_path`.

Failure-mode check: **if this field is renamed in the next kernel, does the load fail, or does the
program read whatever sits at the old offset?**

The user-space side of the same record is `[R:a-bpf-record-is-defined-once]`. Loading on each kernel
is `[R:a-bpf-program-loads-on-every-kernel-it-ships-to]`.

## A kfunc or BPF feature is probed on the kernel it runs on, not assumed from the build host [R:a-kfunc-is-probed-on-the-running-kernel]

> Written down from Linux kernel documentation, BPF > BPF Kernel Functions (kfuncs), 1. Introduction and 3. kfunc lifecycle expectations; libbpf src/bpf_helpers.h (bpf_ksym_exists, __ksym) at master -- read 2026-12-21. The helper and kfunc counts were observed on the running kernel's BTF; the C was not compiled.

A header on the build host says what that host's kernel offered, and says nothing about the target.
Helpers are a stable interface, but the list stopped growing. Kfuncs are not stable. The
kernel documentation says they "can change from one kernel release to another".

```text
running kernel helpers: max id 211 | build-host header helpers: max id 211
kfunc bpf_rcu_read_lock    present in BTF       # kernel 6.6.114
```

```c
extern void bpf_rcu_read_lock(void) __ksym __weak;
extern void bpf_rcu_read_unlock(void) __ksym __weak;

if (bpf_ksym_exists(bpf_rcu_read_lock)) {   /* resolved at load, pruned if absent */
        bpf_rcu_read_lock();
        /* the path that needs it */
        bpf_rcu_read_unlock();
}
```

* **Declare every kfunc `__ksym __weak`, and call it only under `bpf_ksym_exists`.** A kfunc that is
  not weak and is missing fails the load of the whole object. libbpf's macro refuses at compile
  time a symbol that is not weak.
* **Gate helpers and map types inside the program with `bpf_core_enum_value_exists`.** The verifier
  removes the branch the running kernel cannot take.
* **Probe in the loader at start, with `libbpf_probe_bpf_helper`, `libbpf_probe_bpf_map_type` and
  `libbpf_probe_bpf_prog_type`.** Then choose a path, or refuse with the missing feature named.
* **Pin the kernel range a kfunc was tested on**, and treat a kernel outside it as untested. Its
  signature can change without a deprecation you will see.

Failure-mode check: **on the oldest and the newest kernel this ships to, which call fails the load,
and does the loader name it?**

That the load is tried on those kernels is `[R:a-bpf-program-loads-on-every-kernel-it-ships-to]`.

## A kprobe attaches to a symbol the compiler chose, so prefer a tracepoint or fentry, and check the target [R:a-kprobe-names-a-symbol-the-compiler-chose]

> Written down from Linux kernel documentation, Trace > Kernel Probes (Kprobes) and BPF > BPF Type Format (BTF); /proc/kallsyms and /sys/kernel/btf/vmlinux of the running kernel -- read and counted 2026-12-21. On kernel 6.1 in a virtual machine a kprobe on a bare name with only an .isra.0 form failed with No such file or directory, and one on the suffixed name attached, 2026-12-23.

A kprobe names a symbol, and the compiler decides the symbols. It can rename a function with a
`.isra.0` or `.constprop.0` suffix, inline it into some callers, or drop it. A tracepoint is placed
by a kernel developer, and an fentry program needs the function's BTF.

```text
$ python3 btf.py                    # kallsyms and BTF; kernel 6.6.114, nothing attached
vmlinux text symbols: 64002 compiler-suffixed (.isra/.constprop/.part/.cold): 1565
suffixed bases with NO bare-name symbol (kprobe by bare name fails): 1333
examples: ['rapl_event_update.isra.0', 'perf_iommu_stop.part.0', ...]
```

* **Use a tracepoint, or `tp_btf`, where one covers the event.** Kernel developers change
  tracepoints rarely and on purpose. That is a habit, not a promise of ABI.
* **Use fentry and fexit next.** They need a BTF `FUNC` entry for the target. On this kernel,
  2,123 plain text symbols had none.
* **Treat a kprobe as tied to one kernel build.** A suffixed name differs between compilers and
  configurations. Record it as a per-kernel value, never a constant.
* **Check the target at start**: find it in `available_filter_functions` or `/proc/kallsyms`, and
  fail with its name. A missing target found at start is cheaper than one found in production.
* **Test that the probe fires for each call path you rely on.** A function inlined into some
  callers attaches cleanly and never fires for those calls.

Failure-mode check: **if the compiler inlines this function into one more caller, which events stop
arriving, and what would tell you?**

Its cost on a hot path is `[R:a-probe-runs-on-the-core-it-traces]`.

## Fetch the next key before you delete this one, and expect a walk to repeat [R:a-map-walk-is-not-a-snapshot]

> Written down from Commits cilium/ebpf ece30d6; cilium cef0b371c8; calico d584d4df3; bpftrace bfd1c075, diffs read; cilium b5312923d9 and datadog-agent 18a2518408, messages read -- read 2026-12-23.

`bpf_map_get_next_key` finds your key and gives the one after it. If your key has gone, a hash map starts again
from the beginning, and an LPM trie goes on from somewhere else.

```c
int err = bpf_map_get_next_key(fd, NULL, &key);
while (!err) {
        __u32 cur = key;
        err = bpf_map_get_next_key(fd, &cur, &key);   /* first the next one */
        bpf_map_delete_elem(fd, &cur);                /* then the delete */
}
```

```text
keys returned from a map of 1000     5.10     6.1    6.6    6.12     7.0
hash, delete then next              48142   47681      -       -   46900
hash, next then delete               1000    1000      -       -    1000
LPM trie, delete then next            500       -    500     500    1000     500 entries left, except on 7.0
LPM trie, next then delete           1000       -   1000    1000    1000
```

Beside a program that added and deleted keys, one walk of the same map on 6.1 returned 6411 keys.

* **Take the next key first, then delete**, or collect the keys and delete them after the walk.
* **Put a limit on the number of steps.** Beside a busy writer the walk may not end soon by itself.
* **Count a key once.** Put the results in a map of your own by key, or a sum counts some of them twice.
* **A key that has gone before the lookup is not an error.** Go on with the next key.
* **Test the error at the end of the walk.** In cilium/ebpf, `Next` returns false both at the end and after
  `ErrIterationAborted`. Read `Err()`.
* **Read in batches when the map is large.** `bpf_map_lookup_batch` takes whole buckets. This was not run.
* **For a consistent picture, change maps.** Let the program write to one of two inner maps, and read the other.

Failure-mode check: **if entries come and go during this walk, which ones are counted twice, and which are
left?**

The order of a hash map in other languages is `[R:a-hash-map-has-no-order]`.

## Pull the headers into the linear part before you read a packet directly [R:a-packet-header-may-not-be-in-the-linear-part]

> Written down from Commits cilium 53e0819091, 2876483d2d; calico aa3ea6436; katran 60e1b473; ovs e289f5e03, 10173ceaa, diffs read; cilium 2960b5f56a, afaa82e9f1, calico fc5879697 and ovs f1112037d, messages read -- read 2026-12-23.

`data` to `data_end` is the linear part of the packet and not the packet. The rest is in fragments. How much is
linear depends on the sender, the driver and the offload, so your test traffic may never show it.

```c
if (data + 54 > data_end) {                          /* not linear, and perhaps not short */
        if (skb->len < 54)
                return TCX_NEXT;                     /* really short: ARP, or a small UDP packet */
        if (bpf_skb_pull_data(skb, 54))
                return TCX_DROP;
        data = (void *)(long)skb->data;              /* every old pointer is dead */
        data_end = (void *)(long)skb->data_end;
        if (data + 54 > data_end)
                return TCX_DROP;
}
```

```text
at tcx egress, kernels 6.6 and 7.0   length   linear   after bpf_skb_pull_data(skb, 54)
UDP send                                600      600      600
AF_PACKET send through a TX ring        600       14       54
TCP send of 1000 bytes                 1066       66       66        headers only, no payload
```

* **Compare with `skb->len` to learn whether the packet is short.** Compare with `data_end` only to learn
  whether you may read directly.
* **Short is not broken.** 54 bytes are Ethernet, IPv4 and TCP. An ARP request has 42, and so has an empty UDP
  packet. A program that drops all below 54 cuts off the network. Read the protocol first, then its header.
* **Pull what you will read, once, near the start.** For a few bytes `bpf_skb_load_bytes` does it with no pull.
* **Make every pointer again after a pull**, or after any helper that changes the packet. The verifier insists
  on it in BPF. In a kernel module `pskb_may_pull` does the same thing, and nobody insists: Open vSwitch had
  kept old header pointers in two places.
* **Pull the whole length when a UDP packet may come from GRO.** Calico saw a partial pull crash a kernel.
* **XDP has no `skb`.** With multi-buffer XDP the rest is behind `bpf_xdp_load_bytes`. This was not run.
* **Test with a sender that leaves only the Ethernet header linear**: `AF_PACKET` with a TX ring does so.

Failure-mode check: **when this test fails, is the packet short, or are its bytes only somewhere else?**

What the verifier wants from the test itself is `[R:a-bounds-check-is-on-the-register-it-guards]`.

## A per-CPU map keeps other CPUs out, and does not keep out another program on the same CPU [R:a-per-cpu-buffer-has-one-user-at-a-time]

> Written down from Commits falcosecurity/libs 4bbd7852, a3b62311, c8036ab2; tetragon 75469da95, 3653256d4; tracee 35bd8c1b; opentelemetry-ebpf-profiler 83655bb; kernel/trace/bpf_trace.c in the 7.0 source -- read 2026-12-23. Reproduced the same day in virtual machines on kernels 6.1, 6.6, 6.12 and 7.0.0-56 with clang 21.1.8.

A program too big for its 512-byte stack builds its event in a per-CPU map. That is safe from the other
CPUs. A task switch or an interrupt can still start another program on this CPU, and it gets the same slot.

```c
struct buf *b = bpf_map_lookup_elem(&scratch, &zero);   /* PERCPU_ARRAY, shared by two programs */
b->tid = tid;
/* ... a long build; another program may run here ... */
if (b->tid != tid)                                      /* it did: the record is now a mixture */
        __sync_fetch_and_add(&torn, 1);
```

```text
two fentry programs, four threads on one CPU, a build made long on purpose, kernel 7.0.0-56:
default (lazy) preemption   10005 runs     41 records overwritten   1265 per-CPU increments lost
preempt=full                 6682 runs    455 records overwritten   3272 per-CPU increments lost
the same with one program: 0 overwritten, but 100405 runs skipped by the kernel's recursion guard
```

* **Give each program its own scratch map**, unless its hooks run with preemption off and no interrupt
  uses the buffer. fentry, fexit, tp_btf and LSM
  programs stop only migration to another CPU. In the same test two
  kprobes and two syscall raw tracepoints did not collide.
* **Claim the buffer, and test the claim before you send.** Write an owner id first. If it changed, drop the
  record and count it (`[R:a-dropped-event-is-counted]`). Falco does this.
* **Take a free slot from a small pool, or key a hash map by thread, CPU and interrupt level**, when a
  dropped event is not acceptable. The thread id alone is not enough: every idle task has pid 0.
* **Claim with one atomic instruction.** A read followed by a write lets two programs take one slot. An atomic
  that returns the old value needs kernel 5.12; 5.10 refused to load it.
* **Use `__sync_fetch_and_add` on a per-CPU counter too**, if two programs or an interrupt add to it.
* **Read `recursion_misses` in `bpftool prog show`.** The kernel does not start a tracing program that is
  already running on this CPU. That event is lost, and no counter of yours sees it.

Failure-mode check: **if this program stops half way and another one runs on this CPU, which bytes of its
record are still its own?**

A counter shared between CPUs is `[R:a-shared-bpf-counter-is-per-cpu-or-atomic]`.

## A tracing program runs on the core where its event fires, so an isolated core pays for it [R:a-probe-runs-on-the-core-it-traces]

> Written down from Linux kernel include/linux/filter.h at master (__bpf_prog_run: two sched_clock() reads per run while bpf_stats_enabled is set); kernel/bpf/ringbuf.c at master (bpf_ringbuf_commit queues irq_work unless BPF_RB_NO_WAKEUP); Linux kernel documentation, Trace > Kernel Probes (Kprobes) -- read 2026-12-21. The sysctl was read on this machine; nothing was attached or measured.

A tracing program is not a separate observer. It runs on the CPU where the event fired, inside the
thread that fired it, before that thread continues. A probe on a syscall that a latency-critical thread
makes runs on that thread's isolated core.

```sh
# not run here: needs root. Measure only for a window; stats cost two clock reads a run
sysctl -w kernel.bpf_stats_enabled=1
bpftool prog show id 42          # run_time_ns and run_cnt: the mean cost per event
sysctl -w kernel.bpf_stats_enabled=0
```

* **List the cores each program can run on**, from the events it attaches to. A probe on a
  syscall or a scheduler event runs on every core that makes it.
* **Filter first.** Test the CPU or the process against a `const volatile` value at the top of the
  program, before any map lookup, so an untraced core pays a compare and a return.
* **Submit from an isolated core with `BPF_RB_NO_WAKEUP`**, and poll the ring buffer from a
  housekeeping core. The default wakeup raises irq_work on the core that submitted.
* **Measure the cost on the production kernel, under load, with stats on for the window only.**
  The measurement adds its own cost.
* **Prefer fentry to kprobe on a hot function.** A kprobe that cannot use ftrace traps through a
  breakpoint on every hit.

Failure-mode check: **which core runs this program when its event fires, and is that a core whose
latency you are paid to protect?**

The requirement lives at the system layer: `[R:answer-the-requirement-at-its-layer]`. The
measurement matches the regime: `[R:a-measurement-matches-the-regime-it-reports]`. A syscall on the
path is already `[R:no-syscall-on-a-bounded-path]`. A probe makes it cost more.

## A counter that every CPU writes is per-CPU, or updated atomically [R:a-shared-bpf-counter-is-per-cpu-or-atomic]

> Written down from Linux kernel documentation, BPF > BPF_MAP_TYPE_ARRAY and BPF_MAP_TYPE_PERCPU_ARRAY, Usage > Concurrency and Examples > Userspace -- read 2026-12-21. The CPU masks were read on this machine; nothing was loaded; run in virtual machines on kernels 6.1 and 7.0, 2026-12-23: four threads made 4,000,000 plain increments and the count read 3,024,610 on 7.0; the atomic and the per-CPU form were exact.

The same program runs on every CPU at once. A shared map value is one memory location, and `*n +=
1` is a load and a store, so two CPUs that interleave lose an increment.

```c
__u64 *n = bpf_map_lookup_elem(&counts, &key);  /* ARRAY: one slot for all CPUs */
if (n)
        *n += 1;                                /* loses increments under load */
if (n)
        __sync_fetch_and_add(n, 1);             /* exact, but one contended line */
/* PERCPU_ARRAY: one slot per CPU, summed in user space */
```

* **Count hot events in a per-CPU map.** Each CPU writes its own slot, so no other CPU can
  lose an update of yours, and no line bounces between cores. Another program on the same CPU still can:
  `[R:a-per-cpu-buffer-has-one-user-at-a-time]`.
* **Use `__sync_fetch_and_add` for a shared value** that must stay a single number. Every CPU
  then contends for that one cache line.
* **Read a per-CPU value with a buffer for every possible CPU, not every online one.** Size it
  with `libbpf_num_possible_cpus()`. Each element is aligned to 8 bytes.
* **Look up with `bpf_map__lookup_elem`, which takes the size of your buffer.** With a buffer for the online
  CPUs only, it returned -22. `bpf_map_lookup_elem` has no size to check and writes past the end.
* **Test on a host where `possible` and `online` differ**, such as a VM with hotplug slots. Where
  they match, a buffer sized by online CPUs passes the test.
* **Sum the slots in user space, and read the sum as approximate.** The slots are not read at one
  instant.

Failure-mode check: **how many CPUs can run this program at the same moment, and what happens to an
increment when two of them do?**

The cost of the atomic choice is `[R:no-false-sharing-on-a-hot-line]`.

## A program's read-only configuration is set before load, because load freezes it [R:a-skeleton-is-configured-before-load]

> Written down from libbpf src/libbpf.c at master: bpf_object__populate_internal_map ('Freeze .rodata and .kconfig map as read-only from syscall side') and the re-mmap() with PROT_READ for a BPF_F_RDONLY_PROG map after load; aya-rs/aya at main, aya/src/bpf.rs (EbpfLoader::set_global: with must_exist true, load fails with ParseError::SymbolNotFound) -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine.

A `const volatile` global sits in `.rodata`. The loader can write it between open and load. At load
the verifier reads it as a constant and prunes the code it rules out. Then libbpf freezes the map, so
the value is fixed for the program's life.

```c
/* probe.bpf.c */
const volatile bool filter_tgid = false;
const volatile __u32 target_tgid;

/* loader.c */
struct probe_bpf *skel = probe_bpf__open();
skel->rodata->filter_tgid = true;        /* before load: the verifier sees it */
skel->rodata->target_tgid = tgid;
probe_bpf__load(skel);
/* after load, a write to skel->rodata faults: the page is PROT_READ */
```

* **Write every `rodata` value between open and load**, in one function, so the order is visible.
* **Use `const volatile` for what is fixed for the program's life.** The verifier then removes the
  dead branches, and the program on the hot path is shorter.
* **Put configuration that changes at run time in `.bss`, `.data` or a map**, and read it in the
  program on every run.
* **With aya, call `EbpfLoader::set_global` with `must_exist` true.** A misspelled name then fails
  the load and is not set on nothing.

Failure-mode check: **is every write to this program's read-only data before the load call, and
does a misspelled name fail the load?**

## A system-call number means nothing until you know the ABI of the call [R:a-syscall-number-needs-its-abi]

> Written down from Commits tracee 99a2acab, 41658fb6; falcosecurity/libs a13ad07a, b9051b59; tetragon a5aa77af1, 7a6715b08, diffs read; tracee 29f5ee9d and moby 5a345809bc, messages read -- read 2026-12-23.

x86-64 has two tables of system calls, and one process may use both. A 64-bit program reaches the 32-bit table
with `int $0x80`. So the kind of program does not tell you the kind of call.

```c
SEC("raw_tp/sys_enter")
int enter(struct bpf_raw_tracepoint_args *ctx)
{
        struct task_struct *t = (void *)bpf_get_current_task();
        __u32 compat = BPF_CORE_READ(t, thread_info.status) & 2;      /* TS_COMPAT, x86 */
        long id = ctx->args[1];
```

```text
one 64-bit process calls getpid twice; the same on 5.10, 6.1 and 7.0:
through syscall      id 39   compat 0
through int $0x80    id 20   compat 1        20 is writev in the 64-bit table
```

* **Read the ABI for each call**, not once for each process, and not from the ELF class of the program.
* **Send the ABI with the number**, or map the number to one common name before it leaves the program.
* **Give a filter an entry in both tables.** A list of 64-bit numbers alone leaves the 32-bit door open.
  moby met this with `socketcall`, which hides `socket` behind another number.
* **Cut the arguments of a 32-bit call to 32 bits.** The upper half of the register is not part of them.
  Falco repaired this.
* **Test `arch` first in a seccomp filter**, for the same reason. **Then refuse every number from 0x40000000
  up.** Those are x32 calls, and they come with the same `arch`. A filter that denied 39 let 0x40000027 pass,
  and `getpid` answered.
* **On arm64 use the thread flag `TIF_32BIT`**, since `TS_COMPAT` is x86. This was not run.
* **Test with a call through `int $0x80`** from a 64-bit binary. It needs no 32-bit libraries.

Failure-mode check: **what does this program report when a 64-bit process calls through the 32-bit entry?**

Reading a kernel field so that it works on each kernel is `[R:a-kernel-field-is-read-through-core]`. A structure
that differs between the two ABIs is `[R:an-ioctl-struct-is-the-same-for-32-bit]`.

## A verifier rejection is fixed from the register state at the failing instruction [R:a-verifier-rejection-is-read-at-its-instruction]

> Written down from Linux kernel documentation, BPF > eBPF verifier; libbpf src/libbpf.h (bpf_object_open_opts.kernel_log_level, bpf_program__set_log_level) at master -- read 2026-12-21. Not run: nothing may be loaded into the kernel on this machine.

The last line of a verifier log names the symptom, such as `R2 invalid mem access 'scalar'`. The
cause is earlier, at the instruction where that register lost its type or its bounds. A fix made
without finding that instruction holds only while the compiler keeps the same code.

```c
LIBBPF_OPTS(bpf_object_open_opts, opts,
        .kernel_log_level = 2,      /* full log: register state at each instruction */
);
struct probe_bpf *skel = probe_bpf__open_opts(&opts);
```

* **Read the log backwards from the failing instruction** to where the register last changed
  type: a pointer turned into a scalar, or a bound that was lost.
* **Map the instruction to the source** with `llvm-objdump -d -l` on the object, so you know which
  source line the compiler turned into it.
* **Name the fix by the register state it changes.** Write the reason in a comment, such as "keeps
  the bound on r2", not "reordered until it loaded".
* **Record the processed-instruction count with `veristat`** for each program, so a change that
  moves it towards the limit shows up in review.

Failure-mode check: **which register, at which instruction, did this change fix, and would the next
clang release keep it fixed?**

The commonest cause found this way is `[R:a-bounds-check-is-on-the-register-it-guards]`.

## A context is the first parameter of every call that can block, is never stored, and is honoured [R:a-context-is-passed-and-honoured]

> Written down from Commits argo-cd 773bd3ecb; tailscale f29f127a; thanos 9b5f1fe5; containerd 0bc9f7b54, b550526cc; minio b1c849be -- read 2026-12-23, for what was added that day.

A `context.Context` carries a deadline and a cancellation signal down a call chain. It works
only if every function on the way passes it on and every blocking call watches it.

```go
func (s *Store) Load(ctx context.Context, id UserID) (User, error) {
    ctx, cancel := context.WithTimeout(ctx, 2*time.Second)
    defer cancel()
    row := s.db.QueryRowContext(ctx, q, id)   // the Context variant, not QueryRow
    ...
}
```

* **First parameter, named `ctx`**, on every function that does I/O, waits, or calls something
  that does. Use the `...Context` variants: `QueryContext`, `http.NewRequestWithContext`,
  `exec.CommandContext`.
* **Never mint a root below `main`.** `context.Background()` belongs in `main`, tests and
  top-level jobs; `context.TODO()` marks a gap to close. Work that must outlive its request uses
  `context.WithoutCancel(ctx)` (1.21+), which keeps the values and drops the cancellation.
* **Clean up with a context of its own, and give it a deadline.** After a cancellation, a cleanup
  call that takes the same `ctx` fails at once and releases nothing. `WithoutCancel` drops the
  deadline too, so use both:
  `context.WithTimeout(context.WithoutCancel(ctx), cleanupLimit)`. containerd's garbage collector
  had the first half only. One call that never returned held its lock for four and a half hours
  (a9d5caf7f).
* **Work that others will use does not take one caller's context.** That is a shared fetch, a cache fill, an
  unlock, or a connection that lives on after the handler. When the first caller leaves, all the others
  get `context canceled`. Argo CD cancelled a git fetch that several requests waited for, and minio could not
  release a lock. Give such work `WithoutCancel` and a limit of its own.
* **Never store a context in a struct** — the `context` package documentation says so — because
  a stored context outlives the call it described.
* **Always call the cancel function**, usually by `defer cancel()`; `go vet`'s `lostcancel`
  reports a dropped one, which otherwise leaks the timer until the parent ends.
* **Honour it in your own loops**: `select { case <-ctx.Done(): return ctx.Err(); case ... }`,
  and check `ctx.Err()` between steps of long CPU-bound work.
* **Values are for request-scoped data** — a trace ID — never for optional parameters, which
  belong in the signature.

`contextcheck` and `noctx` in golangci-lint report a chain broken by a fresh context and an HTTP
request built without one.

Failure-mode check: **if the caller cancels now, which line in this call chain notices, and how
soon?**

## Keep a length of time in time.Duration, and put the unit in the name of every bare number [R:a-duration-keeps-its-unit]

> Written down from Commits minio 67bd71b7; mimir 73ca8087; thanos 715e1604; nomad fe65d8050 -- read 2026-12-23.

```go
step := req.GetStep()                      // int64; milliseconds, and nothing here says so
d := time.Duration(step) * time.Second     // 60000 becomes 16h40m0s and not 1m0s

func (r Request) Step() time.Duration {    // the unit is named once, where the number comes in
	return time.Duration(r.stepMillis) * time.Millisecond
}
```

* **Convert at the edge, once**, and pass `time.Duration` and `time.Time` inside the program.
* **Name the unit wherever a number must stay**: `stepMillis`, `expires_at_unix`, `timeout_seconds`. That
  covers a field on the wire, an atomic, a database column and a constant.
* **Write the atomic through one function.** minio stored `UnixNano()` in one place and `Unix()` in another. A
  type with `Store(time.Time)` and `Load() time.Time` leaves one unit.
* **`GetNanos()` of a protobuf timestamp is not the time.** It is the part below one second. nomad used it.
  Call `AsTime()`.
* **`encoding/json` writes a `Duration` as nanoseconds.** `{"Timeout":30}` was read as 30ns, and `"30s"` was an
  error. Give a setting its own type with `UnmarshalText` that calls `time.ParseDuration`.
* **Test with a value for which a wrong unit gives a wrong answer.** Zero fits every unit.

Failure-mode check, for each integer that holds a time: **which line says its unit, and does the other side
agree?**

The wrap in `time.Duration(n) * time.Second` is `[R:an-integer-conversion-wraps-silently]`.

## A function that fails half-way releases what it acquired, until the moment it hands it on [R:a-failed-step-releases-what-came-before]

> Written down from Commits caddy 0bbda5c7; containerd a88ce40fd, 2b2b80f55, 9dfbcbbc4, f012617ed; etcd 702fd61ff; nats-server 0a497967; prometheus f31ada2a0 -- read 2026-12-23.

A constructor often acquires one thing and then does something else that can fail. A plain
`defer c.Close()` is wrong there, because on success the caller needs the thing open. So the early
return is written without it, and leaks.

```go
func open(addr string) (_ *Conn, err error) {
    c, err := dial(addr)
    if err != nil { return nil, err }
    defer func() {
        if err != nil { c.Close() }        // only on failure
    }()
    if err := handshake(c); err != nil {
        return nil, err                    // sets the named result, so c is closed
    }
    return c, nil                          // handed on: the caller closes it now
}
```

* **Write the failure release on the line after the acquire**, as a `defer` that reads a named error
  result. It then covers every later `return`, with the ones added next year. A panic leaves the error nil, so
  this does not close: where a caller recovers, release on a flag that only success sets.
* **Name the error result.** Without a name the `defer` reads a local variable that the `return` never
  set.
* **Say where ownership moves.** Where success is not the end of the function, use a flag such as
  `keep := false`, and set it on the line that hands the thing on.
* **Count a started goroutine as acquired.** So is a lock, a temporary file, a map entry or a
  reference count. In containerd a failed exec left its sender goroutine blocked for good, one for
  each attempt.
* **Give the release a live context** if it needs one
  (`[R:a-context-is-passed-and-honoured]`).
* **If the release fails too, record that.** Do not mark the thing as gone when it may still be there.
* **Test the failure.** Make each step fail in turn and count what is still open.

Failure-mode check, for each `return` between an acquire and the hand-over: **what is open here, and
who can still close it?**

`[R:defer-runs-when-the-function-returns]` is the case where the function keeps the thing to itself.
`[R:init-unwinds-in-reverse-what-it-did]` is the kernel-module form.

## Leave a loop with return or a label: break inside select or switch leaves only the select or switch [R:a-loop-exit-names-what-it-leaves]

> Written down from Commits kubernetes 73169fc4c, b04cc4c2f; podman 5f997a70; navidrome ce0db83; dgraph 857e30f; reth c2e84609 -- read 2026-12-23.

```go
for {
	select {
	case <-ctx.Done():
		break              // leaves the select; the loop turns again, and at once
	case v := <-in:
		handle(v)
	}
}
```

`ctx.Done()` stays ready for ever, so this loop also uses a whole core.

* **Write `return` when the function has nothing more to do.** It is the clearest exit.
* **Use a label when it has**: `loop: for { ... break loop }`.
* **Treat a change from `if` to `switch` as a change of meaning.** A `break` that ended the loop now ends the
  `switch`. podman had this for three years.
* **`continue` skips one item, `return` and `break` drop the rest.** "This one already exists" is a reason to
  skip it. For each early `return` in a loop over items, say why the later items do not matter.
* **A loop on a ticker never uses `break` for "nothing to do now".** dgraph's rebalancer ran once and then
  never again.
* **Run `staticcheck`.** SA4011 reports a `break` in `select` or `switch` that does nothing. `go vet` does not.
  No tool reports a wrong `return`.
* **Test with the unusual item first in the list**, and with a cancelled context.

Failure-mode check, for each `break`, `continue` and `return` in a loop: **which statement comes next, and
which items does it never reach?**

A closed channel in the same loop is `[R:only-the-sender-closes-a-channel]`. Rust's `break` leaves the loop
from inside a `match`, so only the second half applies there.

## After a Scan or Next loop, ask for its error [R:a-loop-that-ends-is-asked-why]

> Written down from Commits minikube 5dd0f26cd; cockroach 3941342566; istio 650bdccf; containerd 6e638ad27; moby 745ed9686b; gitea 0e183d81f, c453d09c3; cilium e5400d7b42; pgx 5048785; tools 85bb37444, 749de1fc7 -- read 2026-12-23.

`Scan` and `Next` return `false` for two reasons: the data ended, or something broke. Only `Err` knows
which.

```go
s := bufio.NewScanner(r)
s.Buffer(nil, 1<<20)                       // the longest line you accept: the default is 64 KB
for s.Scan() {
    use(s.Text())
}
if err := s.Err(); err != nil {            // after the loop, not in it
    return fmt.Errorf("read rules: %w", err)
}
```

On Go 1.27.5, three lines with 70,000 bytes in the second gave a loop of one turn and no message. `Err` said
`bufio.Scanner: token too long`.

* **Call `Err` after the loop.** Inside it, `Err` is nil for each whole line. moby and containerd had
  it there.
* **After a broken read, `Scan` first gives you the line that was cut off**, and only then false. A list that
  broke in `allow admin` gave the loop `allow admi`. Where half a line does
  harm, collect, check `Err`, then act.
* **Set the line limit yourself**, or read with `bufio.Reader`, when a stranger or a tool writes the lines.
* **Do the same for `sql.Rows`**: `rows.Err()` after `rows.Next()`. A connection that drops half way ends the
  loop early.
* **When the loop checks something, treat an error as a refusal.** The part you did not read is not approved.
* **Let a tool find it.** `rowserrcheck` in golangci-lint covers `sql.Rows`. For the scanner, run the
  `scannererr` analyzer from `golang.org/x/tools`. Go 1.28 puts it and `sqlrowserr` in `go vet`. Go 1.27 does
  not have them.

Failure-mode check, for each loop over input: **if the source breaks in the middle, which line finds out?**

A reader cut off by `io.LimitReader` ends with no error at all: `[R:decoded-json-is-not-validated]`.

## An interface holding a nil pointer is not nil: return a literal nil, never a typed one [R:a-nil-pointer-in-an-interface-is-not-nil]

An interface value is a (type, value) pair. It equals `nil` only when both halves are empty. A
nil `*MyError` stored in an `error` has a type, so the interface is not nil:

```go
func check() error {
    var e *MyError       // nil pointer
    if bad { e = &MyError{...} }
    return e             // never nil as an error: the caller always sees a failure
}

func check() error {
    if bad { return &MyError{...} }
    return nil           // a literal nil interface
}
```

* **Return `nil` literally** from a function whose result is an interface, on every success
  path. Never route a concrete-typed variable that might be nil into an interface result.
* **Declare error results as `error`**, not as a concrete error type, in any function a caller
  will test against `nil`.
* **The same holds for every interface**: a nil `*bytes.Buffer` passed as an `io.Writer` is a
  non-nil writer that panics on first use.
* **A nil check on an interface does not check what it holds.** Where nil pointers can arrive,
  the method must handle a nil receiver or the constructor must refuse them.

staticcheck's `SA4023` reports a comparison that can have only one answer for this reason, also through a
function that never returns a real nil. `nilness` reports it within one function. It is not in `go vet`:
enable it under `govet` in golangci-lint.

Failure-mode check, for every function returning an interface: **on the success path, is the
value returned the literal `nil`?**

## Return errors across package boundaries; a panic is for broken invariants, and is recovered only where a goroutine starts [R:a-panic-stays-inside-its-package]

Go reports expected failures as values. A panic means the program has reached a state it cannot
reason about — an index out of range, a nil map write, a broken invariant — and it unwinds only
its own goroutine; if nothing in that goroutine recovers, **the process exits**.

* **A library returns errors.** An exported function panics only on programmer error that no
  caller could handle — and a `MustX` variant (`regexp.MustCompile`) is for constants known at
  initialisation, never for runtime input. `[R:no-unwrap-in-production]` is the same line in
  Rust.
* **`recover` works only in a deferred function in the panicking goroutine.** A recover in
  `main` or in the function that started a goroutine does not protect it. A goroutine that must
  survive bad input recovers at its own top level and turns the panic into an error with the
  stack (`runtime/debug.Stack()`).
* **`net/http` recovers a handler's panic**, logs it and drops the connection; it does not
  recover a goroutine the handler starts (`[R:every-goroutine-has-a-way-to-stop]`).
* **Recover at a boundary, then decide.** Converting a panic to an error is right where a
  request ends and its state is discarded; recovering inside shared state and carrying on keeps
  serving from whatever the panic left half-written.
* **Some failures cannot be recovered at all**: concurrent map writes and out-of-memory are
  fatal errors, not panics (`[R:shared-state-is-locked-or-owned]`).

`[R:a-panic-never-crosses-into-python]` is the same boundary for PyO3.

Failure-mode check, for every `panic` and every `go` statement: **if this panics in production,
which goroutine recovers it — or does the process exit?**

## After Put, a pooled buffer belongs to someone else: copy out what you keep [R:a-pooled-buffer-is-not-yours-after-put]

> Written down from Commits fasthttp 74a001d, 0098cd6, 7ce1896; nats-server d1b647e3, 960c45df; pebble 5ab34209; tracee 617f7026 -- read 2026-12-23.

`Put` ends your right to the memory, and nothing checks that you stopped using it. The result is not a
crash: it is another customer's data.

```go
buf := pool.Get().(*bytes.Buffer)
buf.Reset()
defer pool.Put(buf)
encode(buf, v)
return bytes.Clone(buf.Bytes())   // not buf.Bytes(): that memory goes back to the pool
```

* **Copy before you `Put`** whatever leaves the function: a return value, a map entry, a log field, a
  string made with `unsafe`.
* **Know who still holds it.** `Write` may keep the slice in a writer of your own, and an encoder may go on
  in a goroutine after `Write` returned. Wait for that to end, then `Put`.
* **When a new reader appears, ask the question again.** Pebble's buffer was safe until a new feature
  began to read it later.
* **`Reset` on `Get`, not only before `Put`.** An error path that skips the reset gives the next user your
  bytes.
* **`Put` once, on one path.** Two `Put` calls give one buffer to two users.
* **If you are not sure, do not put it back.** The garbage collector is always correct. A lost buffer
  costs an allocation.
* **Pool only after a profile shows the need**, and drop buffers that grew very large.
* **Test under `go test -race` with many goroutines**, each checking that it reads only its own data.

Failure-mode check: **after this `Put`, which slice, goroutine or caller can still reach the memory?**

Why a slice still reaches it is `[R:a-slice-shares-its-backing-array]`. In Rust the borrow checker refuses
this.

## A slice is a view onto a shared array: `append` may or may not copy, so clone when ownership changes [R:a-slice-shares-its-backing-array]

A slice is a pointer, a length and a capacity over an underlying array. Slicing shares the
array; `append` writes into it if there is spare capacity and allocates a new one only if there
is not.

```go
a := make([]int, 3, 10)
b := a[:2]
b = append(b, 99)   // capacity remains: writes a[2]; a changes too
```

* **Clone when a slice changes hands.** A function storing a slice it was given, or returning
  one of its internal buffers, copies it: `slices.Clone(s)` (1.21+). Otherwise caller and
  callee share every later write.
* **Clone the inner slices and maps as well.** `slices.Clone` and `maps.Clone` copy one level.
  After `b := slices.Clone(a)`, the write `b[0].Options[0] = "rw"` still changes `a`. containerd
  used the clone and kept the bug (b73b82f2a). A test that takes its "before" copy the same way
  cannot see it.
* **Never `append` to a slice that others hold**, even to build a temporary value. Two calls of
  `append(stored, x...)` can write the same spare capacity, and the first result then changes. Use
  `slices.Concat(stored, x)`. Caddy built a password cache key this way, across concurrent requests
  (f89626aa).
* **Cap a subslice you will append to**: the full slice expression `s[lo:hi:hi]` sets capacity
  equal to length, so the next `append` must allocate.
* **A small subslice keeps the whole array alive.** Copy the bytes you keep out of a large
  read buffer, or the buffer cannot be collected.
* **`range` hands out copies.** `for _, v := range items { v.Count++ }` changes the copy; write
  `items[i].Count++`, or hold pointers deliberately.
* **Maps are shared the same way.** Assigning a map copies the reference — `[R:a-copy-is-one-level-deep]`, as in Python, and
  `[R:a-view-is-not-a-copy]`, as in Java.

Failure-mode check, for every slice that crosses a function boundary or is appended to: **who
else holds this backing array, and would they see this write?**

## Compare two times with Equal, never with ==, and never as a map key [R:a-time-is-compared-with-equal]

> Written down from Commits rclone c4531daa4; nats.go 5a64802; hugo b44b698e; VictoriaMetrics 86cf5b47e -- read 2026-12-23.

A `time.Time` holds an instant, a location, and sometimes a monotonic reading. `==` compares all three.

```go
t := time.Now()
b, _ := json.Marshal(t)
var back time.Time
_ = json.Unmarshal(b, &back)

t == back              // false
t.Equal(back)          // true
t == t.Round(0)        // false: only the monotonic reading went
```

Run on Go 1.27.

* **Use `Equal`, `Before`, `After` or `Compare`.** Use `IsZero` for "not set".
* **Make a map key from `t.UTC().Round(0)`**, or from `t.UnixNano()` for years 1678 to 2262. Outside them, the
  zero time included, the number wraps. A lookup with `t.UTC()` missed the entry
  stored under `t`.
* **Look for hidden comparisons**: `==` on a struct that holds a time, `reflect.DeepEqual`, a generic
  `comparable`, an `any` compared with an `any`. hugo's template functions had the last one, and the first
  repair missed one function.
* **With a `*time.Time`, `==` compares addresses.** nats.go did that, and an unchanged setting was refused as a
  changed one. Test for nil, then call `Equal`.
* **Cut both sides to the same precision before you compare** with a time that went through a database or a
  file system. `Equal` compares nanoseconds.

Failure-mode check: **would this still be equal if one side had been written to a file and read back?**

Go to `time.Since` for how long something took, because it uses the monotonic reading.

## Cut a prefix or a suffix with CutPrefix or CutSuffix: Trim, TrimLeft and TrimRight take a set of characters [R:a-trim-takes-a-set-of-characters]

> Written down from Commits rclone 5d85e6bc9; ingress-nginx cfc7cbc; syncthing e6866ee9; k3s 80bc4519; tailscale ec1e67b1a; telegraf 755b2ec -- read 2026-12-23.

The second argument looks like a word and is read as a set of letters.

```go
strings.TrimLeft("www.wiki.org", "www.")        // "iki.org"
strings.TrimPrefix("www.wiki.org", "www.")      // "wiki.org"
strings.TrimRight("mason.json", ".json")        // "ma"
strings.TrimRight("node-10-1700000123", "-0123456789")   // "node": the 10 went as well

host, ok := strings.CutPrefix("www.wiki.org", "www.")    // "wiki.org", true
```

The results are from Go 1.27. A test with `www.example.org` passes with both forms.

* **Remove a fixed text with `CutPrefix` or `CutSuffix`** (1.20). They also say whether it was there.
* **Remove a variable tail by its separator**: `strings.LastIndexByte(s, '-')`, then slice.
* **Keep `Trim`, `TrimLeft` and `TrimRight` for real sets**, such as `"/"` or `" \t"`, where any number of
  them in any order may go.
* **Read a set letter by letter.** Tailscale's set of digits had no 6, and `365d` did not parse. Use
  `strings.TrimRightFunc` with a function that names the class.
* **Run `staticcheck`.** SA1024 reports a set that holds one character twice, such as `"www."` or `"uuid:"`. No
  character repeats in `".json"`, and it says nothing there. `go vet` reports neither.
* **Test with a value that begins or ends with a letter of the affix.**

Failure-mode check: **would the result be right if the rest of the text began with one of these letters?**

In Rust, `trim_start_matches` takes the whole text but removes it again and again. `strip_prefix` removes it
once.

## Every type's zero value is either valid or unreachable: a domain value is a defined type built by its constructor [R:a-zero-value-is-a-state]

> Written down from Commits hugo 6f42cfbc; minio 0ba8c0a1; VictoriaMetrics de9481208; nats-server c9098475 -- read 2026-12-23, for what was added that day.

In Go every variable starts at its type's zero value, and any package can write `T{}` for an
exported struct. So each type either makes its zero value useful — `sync.Mutex`,
`bytes.Buffer` — or makes invalid values impossible to obtain.

```go
type UserID struct{ v string }                 // unexported field: no literal from outside

func ParseUserID(s string) (UserID, error) {
    if !validID(s) { return UserID{}, fmt.Errorf("user id %q: %w", s, ErrMalformed) }
    return UserID{v: s}, nil
}
func (u UserID) String() string { return u.v }
```

* **Domain values are defined types.** Go's defined types are distinct — `type UserID string`
  and `type OrderID string` do not mix without a conversion, which TypeScript cannot offer
  (`[R:brand-a-domain-identifier]`) — so `[R:newtype-liberally]` costs nothing here.
* **A defined type over a basic type still accepts untyped constants and conversions**:
  `UserID("")` compiles anywhere. Where a value has invariants, wrap it in a struct with an
  unexported field, so the constructor is the only way in (`[R:parse-dont-validate]`,
  `[R:private-fields-only]`).
* **The zero value is never a sentinel** for "absent" (`[R:no-sentinel-values]`). Absence is a
  pointer, a second `ok` result, or a type of its own; `time.Time{}` is a real instant in year 1,
  not "no time".
* **Make the zero value safe where you can**: methods that work on a nil map field by
  allocating lazily, or document that only the constructor's result is valid.
* **A nil map can be read and not written.** `m[k] = v` panics with "assignment to entry in nil map". So a map
  field is made in the constructor, and a decoded or optional map is checked before the first write. hugo,
  minio, VictoriaMetrics and NATS each shipped this. In NATS the map was nil because an earlier error had been
  dropped.
* **Test a time for "not set" with `IsZero`**, and compare two times with `Equal`
  (`[R:a-time-is-compared-with-equal]`).

Failure-mode check, for every exported type: **what does `T{}` mean, and can a caller pass one
where a valid value is required?**

## Test for an empty string before you split it, because Split returns one empty element [R:an-empty-string-splits-into-one-element]

> Written down from Commits syncthing 479712cd; delve af54701; moby 47917135da -- read 2026-12-23.

```go
strings.Split("", ",")      // [""], length 1
strings.Split("a,", ",")    // ["a" ""], length 2
strings.Fields("")          // [], length 0

func list(s string) []string {
	return strings.FieldsFunc(s, func(r rune) bool { return r == ',' })   // no empty items
}
```

Run on Go 1.27. `strings.SplitSeq("", ",")` also gives one turn.

* **Use `strings.Fields` or `FieldsFunc`** where an empty item has no meaning.
* **Where it has one, test `s == ""` first**, and return no items.
* **Decide what `a,,b` and a comma at the end mean.** Refuse them with an error or skip them. Do not hand an
  empty name on.
* **Parse the list once, where the setting is read**, into a slice of checked values. Then `len(peers) == 0`
  is true when there are none.
* **Remember the way back.** `strings.Join(nil, " ")` is `""`, and splitting that gives one item. moby sent a
  list of capabilities to a second process in this way.
* **Test with the setting absent, empty, and with a separator at the end.**

Failure-mode check: **how many items does this give when the setting is empty?**

Rust's `"".split(',')` gives one empty item too, and `split_whitespace` gives none.

## Integer arithmetic and conversions wrap without error: range-check before narrowing, and size types deliberately [R:an-integer-conversion-wraps-silently]

Go integer arithmetic wraps on overflow, and a conversion between integer types keeps the low
bits. Neither is an error and neither panics:

```go
var n int64 = 3_000_000_000
int32(n)        // -1294967296
uint32(-1)      // compile error for a constant; for a variable, 4294967295
```

* **Range-check before narrowing**, in one function that returns an error
  (`[R:parse-wide-then-range-check]`): parse into the widest type, compare against the target's
  bounds (`math.MaxInt32`), then convert. `gosec`'s `G115` reports a narrowing conversion with
  no check.
* **Add up in a wider type than the items.** Two `uint32` weights can sum to 0. In grpc-go that made
  each share `+Inf` and a loop that never ended (609c383f).
* **Compare a length before converting or adding to it.** With `n` read from the input,
  `len(buf) < 8+n` wraps and `len(buf) < int(n)` can turn negative, so a huge length passes.
  Check `len(buf) >= 8` first, then refuse `n > uint64(len(buf)-8)`. NATS (f04c3b43) and Prometheus
  (f2c3da8ba) each shipped the wrong form.
* **`int` is 32 bits on 32-bit platforms.** Sizes and counts that can exceed 2^31 — file
  offsets, byte totals, nanosecond durations — are `int64` or `uint64` explicitly.
* **Signed for arithmetic, unsigned for bit patterns.** `uint` subtraction below zero wraps to a
  huge value, so `len(a) - len(b)` on unsigned types is a trap.
* **The lowest value stays negative.** For `math.MinInt64`, both `-n` and `n / -1` give it back unchanged, with
  no panic. Take the size as `uint64(-n)`, which is right for it too. pgx printed two minus signs (25eeda2),
  and Go's own `go/constant` had the division (af824cc606).
* **`time.Duration` is an `int64` of nanoseconds**: `time.Duration(n) * time.Second` overflows
  past about 292 years, and `time.Second * time.Duration(f)` truncates a float.
* **Where overflow must be an error**, check it: `math/bits.Add64` and `Mul64` report the carry;
  `math/big` holds unbounded integers.

Money is never a float and never an `int` that can wrap (`[R:money-is-not-a-float]`).

Failure-mode check, for every integer conversion: **what is the largest and the most negative
value that can arrive here, and does the target type hold both?**

## Go has no closed enum: make the zero constant invalid, and let a linter check every switch [R:an-iota-constant-is-not-a-closed-set]

Go has no enum. An `iota` block is a list of integer constants of a defined type; nothing stops
`State(42)`, and a `switch` that omits a constant compiles.

```go
type State int

const (
    StateUnknown State = iota   // zero: what an unset field holds, and invalid
    StatePending
    StateActive
    StateClosed
)
```

* **The zero constant means "unset"**, and is refused by whatever parses a `State`, so a
  forgotten initialisation is detectable rather than silently `Pending`
  (`[R:a-zero-value-is-a-state]`).
* **Exhaustiveness is a linter's job here**: `exhaustive` in golangci-lint reports a `switch`
  on an enum-like type that misses a constant. Turn it on in the gate, with `default` not
  counted as covering — the guarantee `[R:a-discriminated-union-ends-in-never]` gets from the
  TypeScript compiler.
* **Variants carrying different data are a sum type**: an interface with an unexported marker
  method, implemented only by the variant structs in that package, and a type switch over it.
  `gochecksumtype` checks those switches are exhaustive. This is as close as Go gets to
  `[R:seal-the-alternatives]`.
* **Parse at the boundary**: a `State` arriving as text or a number goes through one function
  that refuses unknown values; generate `String()` with `stringer`.
* **No bare `bool` for a named state** where a third value is plausible.

Failure-mode check: **if a constant is added tomorrow, which tool tells me every switch that
does not handle it?**

## `defer` runs when the function returns, not the block, and a deferred Close on a written file is checked [R:defer-runs-when-the-function-returns]

`defer` schedules a call for when the **surrounding function** returns — not the loop body or
the block.

```go
for _, p := range paths {
    if err := process(p); err != nil { return err }   // each file closed per iteration
}

func process(p string) error {
    f, err := os.Open(p)
    if err != nil { return err }
    defer f.Close()                                    // runs when process returns
    ...
}
```

* **A resource opened in a loop is closed in the loop**: move the body into a function so its
  `defer` runs per iteration, or close explicitly before the next one.
* **A Close that can lose data is checked.** For a written file, `Close` (and `Sync` where
  durability matters) may report the failed write:

  ```go
  defer func() {
      if cerr := f.Close(); cerr != nil && err == nil { err = cerr }
  }()
  ```

  with a named `err` result. For a read-only file a deferred Close may ignore its error, on
  purpose and said so.
* **Arguments are evaluated at the `defer`**: `defer log.Println(time.Since(start))` logs
  almost zero. Defer a closure to read values at return time.
* **Pair every acquire with its release on the next line**: `mu.Lock(); defer mu.Unlock()`,
  `ctx, cancel := ...; defer cancel()`. An `Unlock` written by hand before each `return` is
  missing from the next `return` that someone adds. NATS fixed that in several functions at once
  (6172909b).
* **What the function hands on is released only on failure**:
  `[R:a-failed-step-releases-what-came-before]`.

`[R:close-what-you-open]` and `[R:a-with-block-owns-the-resource]` are the Java and Python forms.

Failure-mode check, for every `defer`: **when exactly does this run — and if it fails, who hears
about it?**

## Every error is checked, wrapped with `%w` and context, and matched with errors.Is or errors.As [R:every-error-is-checked-and-wrapped]

> Written down from Commits cockroach 2c0f584e05; temporal de1164621; consul 11e7a0d54; minio dc888659; cilium 34c3f3aaf2; vault 912a9e06d -- read 2026-12-23, for what was added that day.

```go
cfg, err := os.ReadFile(path)
if err != nil {
    return Config{}, fmt.Errorf("read config %s: %w", path, err)
}
```

* **Check every error.** `_ = f.Close()` and a call whose error result is never assigned are
  both a decision to lose a failure. `errcheck` reports the second. It reports `_ =` only with
  `check-blank: true`, which is off by default. Where ignoring is genuinely right, say why on that line.
* **Assign to the `err` that is returned.** `:=` in an inner block or a closure makes a second `err`, and the
  outer one stays `nil`. In cockroach a `sync.Once` lost a failed installation this way. Declare the other
  results first and use `=`. `govet`'s `shadow` reports it. It is off by default.
* **Wrap with context, using `%w`.** The message adds what this layer knows — the path, the ID,
  the operation — and `%w` keeps the original inside it. `%v` flattens it to text, and every
  `errors.Is` above that point stops matching.
* **Match with `errors.Is` and `errors.As`**, never `err == ErrX` on a value that may be
  wrapped, and never `strings.Contains(err.Error(), ...)`. A message is for people; it changes
  without notice.
* **Handle or return, not both.** Logging an error and then returning it reports one failure
  once per layer. The layer that decides what happens next logs it.
* **Errors a caller must branch on are declared**: a sentinel `var ErrNotFound = errors.New(...)`
  for an identity, or a struct type carrying the fields, matched with `errors.As`
  (`[R:errors-name-what-failed]`). `errors.Join` (1.20+) combines several.

`[R:catch-only-what-you-can-handle]` and `[R:exceptions-name-what-failed]` are the Python and
Java forms.

Failure-mode check, for every error this function receives: **if it happens in production, does
the log line say which input, at which layer, caused it?**

## Every goroutine has an owner that waits for it and a signal that stops it [R:every-goroutine-has-a-way-to-stop]

> Written down from Commits vault 3ba802d8d; minio 472c2d82; VictoriaMetrics 2655c02d5; etcd 625333c8b -- read 2026-12-23, for what was added that day.

`go f()` returns nothing: no handle to wait on, no way to cancel, no error. Everything a
goroutine needs to finish cleanly has to be given to it.

```go
g, ctx := errgroup.WithContext(ctx)
for _, u := range urls {
    g.Go(func() error { return fetch(ctx, u) })   // stops when ctx is cancelled
}
if err := g.Wait(); err != nil { ... }            // waits for all; first error cancels the rest
```

* **An owner waits for it.** `errgroup.Group` when the goroutines can fail, `sync.WaitGroup`
  (`wg.Go`, 1.25+) when they cannot. The function that starts goroutines returns only after
  they have finished, unless it hands them to something that outlives it and will wait.
* **A signal stops it.** Every loop and every blocking send or receive also selects on
  `ctx.Done()` (`[R:a-context-is-passed-and-honoured]`). A goroutine blocked on a channel nobody
  will ever read is leaked for the life of the process.
* **Call `wg.Add` before the `go` statement**, or use `wg.Go`. Inside the goroutine it can run after `Wait`,
  which then returns early. After shutdown has begun, `Add` must not run at all: check a closed flag and call
  `Add` under one lock. Vault, minio, etcd and VictoriaMetrics each repaired one of the two.
* **A goroutine never waits for itself.** A worker that calls the `Stop` which waits for that worker
  never returns. NATS did this on one error path (0ec3ef3a). The worker reports the failure and
  returns, and its owner does the stopping.
* **Start it after the last step that can fail**, or stop it on that failure path
  (`[R:a-failed-step-releases-what-came-before]`).
* **Bound how many run.** One goroutine per item of unbounded input is unbounded concurrency:
  `g.SetLimit(n)` or a worker pool
  (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`).
* **A panic in a goroutine ends the process.** `recover` works only in the goroutine that
  panicked, so a long-lived worker that must survive bad input recovers in its own deferred
  function (`[R:a-panic-stays-inside-its-package]`).
* **Tests check for leaks**: `go.uber.org/goleak` fails a test that leaves goroutines running.

`[R:every-task-has-an-owner]` is the Python asyncio form.

Failure-mode check, for every `go` statement: **who waits for this goroutine, and what makes it
return if the caller has gone?**

## Use filepath for files on this machine, and path for every name that another system reads [R:filepath-is-for-this-machine-only]

> Written down from Commits minikube 001c4fc7b; seaweedfs 01fc31cb; hugo 4eb1650b; cli 927e4c7; act 014d71a -- read 2026-12-23.

| Go 1.27 on Windows | `filepath` | `path` |
|---|---|---|
| `Join("var", "lib", "etcd")` | `var\lib\etcd` | `var/lib/etcd` |
| `Base` of `C:\u\a.yml` | `a.yml` | `C:\u\a.yml` |
| `Match("a*", "a/b")` | **true** | false |
| `IsAbs("/etc")` | false | true |

On Linux, `filepath` gave the `path` column in all four rows.

* **Ask who opens the name.** This process, on this machine: `filepath`. A container, a cluster, a bucket, a
  URL, an archive, an `fs.FS` or `embed.FS`: `path`.
* **Give remote paths a type of their own**, such as `type GuestPath string` with its own `Join`. Then the
  compiler keeps the two apart, and a wrong import does not.
* **Convert once, where a name crosses over**: `filepath.ToSlash` on the way out, `filepath.FromSlash` or
  `filepath.Localize` on the way in. Localize also refuses a name that this system cannot hold.
* **`ToSlash` on Linux changes nothing.** A Windows path that arrives on a Linux server keeps its backslashes.
* **Build a URL with `net/url`.** `path.Join("https://h.example", "v1")` gives `https:/h.example/v1`. Use
  `url.JoinPath`.
* **Run the tests on Windows too.** For a folder that holds only remote paths, let `depguard` forbid
  `path/filepath`. minikube left a warning in the import list.

Failure-mode check, for each `Join`: **which system will open this name, and which separator does it use?**

A path from outside is cleaned first: `[R:a-path-has-one-form-before-it-is-judged]`.

## Only the sender closes a channel, once; know which channel operations block forever and which panic [R:only-the-sender-closes-a-channel]

> Written down from Commits moby fb0f15c89a, f138a5bba9; minio 7fd76dbb; traefik 09d5f597; prometheus 240ced237 -- read 2026-12-23, for what was added that day.

| Operation | nil channel | open | closed |
|---|---|---|---|
| send | blocks forever | blocks until received or buffered | **panics** |
| receive | blocks forever | blocks until sent | zero value, `ok == false` |
| close | **panics** | closes | **panics** |

* **The sender closes, exactly once**, and only to tell receivers no more values will come. A
  receiver never closes. With several senders, a coordinator closes after all have finished:
  `wg.Wait(); close(ch)`.
* **If you cannot wait for every sender, never close the data channel.** Close a separate `done`
  channel, and send with `select { case ch <- v: case <-done: }`. An open channel that nobody holds
  is collected like any other value. containerd (1dcd765fa) and NATS (698c76e9) both closed at
  shutdown, panicked on a late send, and fixed it by removing the close.
* **A channel ranged over must be closed**, or the `range` never ends.
* **Receive with `v, ok := <-ch`** where a closed channel is possible; a closed channel delivers
  zero values forever, which look like data.
* **A buffer is a capacity decision, not a fix.** Size 1 for a single result that must not
  block its sender; otherwise unbuffered, or a bound you can justify. Growing a buffer to stop a
  deadlock moves it to the day the buffer fills.
* **Make `Close` safe to call twice** with `sync.Once`. Teardown is retried after a partial failure, and
  the second `close(ch)` panics. moby, minio and traefik each had this.
* **When a channel is closed, `return` or use a label.** A `break` inside `select` leaves only the
  `select`, and the loop then spins on zero values (prometheus 240ced237, moby f138a5bba9). The general rule is
  `[R:a-loop-exit-names-what-it-leaves]`.
* **A nil channel disables a `select` case** — useful deliberately, a hang accidentally.
* **Every blocking send or receive has an exit**: a `select` that also watches `ctx.Done()`
  (`[R:a-context-is-passed-and-honoured]`).
* **A `select` with a `default` in a loop is a busy-wait** that burns a core.

Failure-mode check, for every channel: **who closes it, and what happens to each goroutine
blocked on it if the other side has already gone?**

## Data reached by two goroutines is owned by one, or guarded by a lock that is never copied [R:shared-state-is-locked-or-owned]

> Written down from Commits badger 0c13869; syncthing d324b2ac; pebble b47118f1 -- read 2026-12-23, for what was added that day.

"Do not communicate by sharing memory; share memory by communicating." Where memory is shared
anyway, every access goes through the same lock.

* **One owner, or one lock.** Either a single goroutine owns the data and others ask it through
  a channel, or a `sync.Mutex` (or `RWMutex`) sits beside the data it guards, and every read and
  write — reads included — happens under it. Put the mutex in the struct directly above the
  fields it guards and say so.
* **A map is never written concurrently.** The runtime detects it and stops the process with
  `fatal error: concurrent map writes`, which `recover` cannot catch. `sync.Map` suits only two
  patterns (write-once keys, disjoint key sets); a mutex and a plain map is the default.
* **Never copy a lock.** A struct holding a `sync.Mutex` is passed by pointer and given pointer
  receivers; a copy has its own mutex and guards nothing. `go vet`'s `copylocks` reports it.
  The same holds for `sync.WaitGroup`, `sync.Once` and `atomic` types.
* **Counters and flags use `sync/atomic`'s typed values** (`atomic.Int64`, `atomic.Bool`), not
  a plain field read without a lock.
* **A plain `int64` used with `atomic.AddInt64` panics on 32-bit systems** unless it lies on a multiple of
  8 bytes, with `unaligned 64-bit atomic operation` (run with GOARCH=386, Go 1.27; `go vet` was silent).
  The typed values align themselves. lnd (19440c1e), consul (dce59d927), kubernetes (ffcf653e0), nats.go
  (377cdca) and btcd (764893c) each had to move a field to the top of its struct.
* **Hold a lock briefly**, never across I/O or a channel operation, and take several in one
  fixed order. Prometheus sent on a full channel with the lock held, and the receiver needed the
  same lock (a11e73edd).
* **Never take a read lock twice in one call chain.** Once a writer waits, a new `RLock` waits behind it,
  also in the goroutine that already has one, and nobody moves. Badger (0c13869), Syncthing (d324b2ac)
  and Pebble (b47118f1) each had it. Split off an inner function that expects the lock to be held.
* **Do not call a function you were given with the lock held.** A callback or a constructor can
  come back for the same lock. Collect what to call, unlock, then call it.
* **After unlocking, check again before you write.** Caddy deleted a failed pool entry by its key,
  when another goroutine had already replaced it (99687582).

`go test -race` is the reader for this rule (`[R:the-go-compiler-is-not-the-whole-checker]`).
`[R:the-gil-is-not-a-lock]` is the Python form.

Failure-mode check, for every variable a goroutine closure captures: **who else writes this, and
what orders their accesses?**

## vet, staticcheck, errcheck and the race detector run in the gate: `go build` passing proves little [R:the-go-compiler-is-not-the-whole-checker]

> Written down from Commits tools 749de1fc7 -- read 2026-12-23, for what was added that day.

Go's compiler is deliberately small. It refuses an import or a local that nothing uses, and
very little else; the checks that catch real defects live in separate tools, and none runs unless the gate
runs it.

* **`go vet ./...`** — printf verbs against their arguments, copied locks (`copylocks`), a
  `context.CancelFunc` never called (`lostcancel`), unreachable code, struct tags that do not
  parse, `wg.Add` inside the new goroutine (`waitgroup`). `nilness` and `shadow` are not part of it: enable
  them under `govet` in golangci-lint. From Go 1.28 it also reports a `bufio.Scanner` or `sql.Rows` loop
  whose `Err` nobody reads (`[R:a-loop-that-ends-is-asked-why]`).
* **`staticcheck`** and **`errcheck`** — through `golangci-lint`, whose defaults include both.
  Commit the configuration (`.golangci.yml`) so every machine and CI run the same set, and add
  the analyzers this set names: `exhaustive`, `gochecksumtype`, `bodyclose`, `noctx`,
  `contextcheck`, `gosec`.
* **`go test -race ./...`** — the race detector instruments memory accesses and reports a race
  the run actually executed. It finds nothing on a path the tests do not run, so it belongs on
  the tests that exercise concurrency, in the gate, every time.
* **`govulncheck ./...`** — reports a known vulnerability only when the code calls the affected
  function, which keeps its findings worth reading.

Pin the tools' versions (a `tool` directive in `go.mod`, Go 1.24+), or a new linter release
changes the verdict of an unchanged commit.

This is `[R:guarantee-needs-a-reader]` for a toolchain that ships its readers separately;
`[R:a-bundler-strips-types-it-never-checks]` is the TypeScript form.

Failure-mode check: **if I ignore an error or race on a map now, which command in the gate
fails?**

## The `go` line in go.mod decides language semantics, including whether a loop variable is per iteration [R:the-go-directive-decides-loop-semantics]

Since Go 1.22 each iteration of a `for` loop has its own variable, so a closure or goroutine
started in the loop captures that iteration's value. The new meaning applies only to packages
in a module whose `go.mod` says `go 1.22` or later. Below that, one variable is shared by every
iteration:

```go
for _, job := range jobs {
    go func() { run(job) }()   // go 1.22+: each job. go 1.21 or lower: usually the last job, many times
}
```

* **Keep the `go` directive at or above 1.22**, and treat lowering it as a change in language
  semantics, not a compatibility tweak.
* **Code copied between modules carries the reader's assumption, not the semantics.** Before
  moving loop code into a module with an older directive, check the directive.
* **Know what the directive also sets**: since 1.21 it is a minimum toolchain requirement, and
  the `toolchain` line may select a newer compiler; neither changes which semantics apply.
* **Pass the value explicitly where clarity matters** — `go run(job)` or a parameter — so the
  meaning does not depend on the module at all.

`go vet`'s `loopclosure` reports the capture in modules below 1.22.

`[R:a-closure-binds-the-name-not-the-value]` is the same hazard in Python, which has no
directive to fix it.

Failure-mode check, for every closure created in a loop: **which `go` version does this
module's go.mod declare?**

## Return the error to main: log.Fatal and os.Exit run no deferred call [R:a-fatal-log-runs-no-defer]

> Written down from Commits runc 0688288; nebula 8c50fc3; headscale 095844e -- read 2026-12-23.

```go
func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)                       // the only one in the program
	}
}

func run() error {
	dir, err := os.MkdirTemp("", "job")
	if err != nil { return err }
	defer os.RemoveAll(dir)              // runs on every return; after log.Fatal it does not
	...
}
```

With `log.Fatalf` in the place of `return`, the folder was still there after the program had ended (Go 1.27).
`go vet` said nothing.

* **Allow one `os.Exit`, in `main`, after everything has returned.** Give `main` no `defer` of its own.
* **Return an error from everything else**, also from code that starts a server.
* **In a goroutine, send the error to the owner**: `errgroup`, or a channel that `main` reads. The owner then
  stops the others.
* **Bind the port before you start the goroutine**, so that "address in use" is an ordinary return value.
* **In a test, `log.Fatal` ends the test program**, and the other tests do not report. Use `t.Fatal`, and only
  in the goroutine of the test.
* **A library never ends the process of its user** (`[R:a-panic-stays-inside-its-package]`).

Failure-mode check, for each `Fatal` and `Exit`: **which deferred calls are waiting at this moment, in this
goroutine and in the others?**

The Rust form is `[R:an-exit-runs-no-destructor]`.

## Make one first attempt and then loop over the retries, so that the limit means what its name says [R:a-retry-limit-counts-retries]

> Written down from Commits franz-go d0cb921; rqlite 18bf670; cpython e64395e8eb; authentik aa209efa9 -- read 2026-12-23.

```go
func try(retries int, f func() error) error {
	err := f()                       // the attempt that is always made
	for range retries {              // and then the retries
		if err == nil { return nil }
		err = f()
	}
	return err
}
```

| retries | calls with `tries++` and `tries >= retries` | calls here |
|---|---|---|
| 0 | 1 | 1 |
| 1 | **1** | 2 |
| 3 | **3** | 4 |

Run on Go 1.27.

* **Write the first attempt outside the loop.** Then no comparison is left to get wrong.
* **Choose one word and keep it.** "Attempts" includes the first and "retries" does not. Use the same word in
  the setting, the variable, the log line and the documentation.
* **Give "for ever" and "never" their own values** (`[R:no-sentinel-values]`). A limit of 0 is read both ways.
* **Do not sleep after the last attempt.**
* **Test the number of calls** for a limit of 0, 1 and 3, with a function that always fails, and for one that
  succeeds on the last try.

Failure-mode check: **with the limit set to 1, how often does the other side see the request?**

How long to wait between them is `[R:a-wait-is-capped-before-it-grows]`.

## Rebuild the request body before each retry [R:a-second-try-needs-a-new-body]

> Written down from Commits rclone 9dfc34699, 4af0c1d90; cockroach 7ade4de6cb; tidb e2d3047ca; caddy a5e7c6e2, d52d0971; go b69f50faef -- read 2026-12-23.

A body is a reader, and a reader is used up. The first attempt reads it to the end.

```go
body := strings.NewReader("order 8")
for range 2 {
    req, _ := http.NewRequest("POST", url, body)
    client.Do(req)                               // the server received "order 8", then ""
}
```

Both calls returned no error on Go 1.27.5. When the same `*http.Request` was sent again on a new connection,
it failed with `http: ContentLength=7 with Body length 0`. On a kept connection it worked, because the
transport called `GetBody` itself. So a test against a local server may not find this.

* **Build the request inside the loop**, from bytes or from a function that opens the source again.
* **Or ask for a new body before each try**: `req.Body, err = req.GetBody()`. `http.NewRequest` sets `GetBody`
  only for `*bytes.Reader`, `*bytes.Buffer` and `*strings.Reader`. For another reader it is nil: set it.
  It is nil too when there is no body, so test it before the call, or a GET panics.
* **In a proxy, decide before the first byte.** To retry, you must keep the body, and that needs a limit. If
  it is too large to keep, do not retry.
* **Close the answer of the failed attempt**, or its connection is lost.
* **Test it with a server that closes the connection after the first request**, and compare what it received.

Failure-mode check, for each retry: **who read this body before, and what puts it back to the start?**

Whether the request may be sent twice at all is `[R:a-retried-request-acts-once]`.

## Wait for every process that you start, once, and only after you have read its output [R:a-started-process-is-waited-for]

> Written down from Commits kopia 35a69db; rclone ee92673e1; navidrome e6d717c; zellij 19c15917; ripgrep 5af7707 -- read 2026-12-23.

A finished process stays in the table until its parent asks for the result. Killing it does not ask.

```go
cmd := exec.CommandContext(ctx, "ffmpeg", args...)
out, err := cmd.StdoutPipe()
if err != nil { return err }
if err := cmd.Start(); err != nil { return err }
stop := context.AfterFunc(ctx, func() { out.Close() })   // a grandchild may still hold the pipe
defer stop()

_, copyErr := io.Copy(w, out)             // first read to the end
if copyErr != nil { cancel() }            // the reader gave up: end the process
return errors.Join(copyErr, cmd.Wait())   // then wait, on every path
```

* **Prefer `Run` or `Output`.** They start, read and wait.
* **After `Kill`, call `Wait` as well.** On Linux the process was `Z` (zombie) until `Wait` ran.
* **Read before you wait.** `Wait` closes the pipe. With `go cmd.Wait()` right after `Start`, a reader that came
  20 ms late got `file already closed` and no bytes. In the right order it got all 60000.
* **Call it once.** The second call is an error. If two places may need the result, use `sync.OnceValue`.
* **With `StdoutPipe`, close the pipe yourself when the context ends.** `WaitDelay` does not help your own read:
  with a limit of 200 ms and a `WaitDelay` of 300 ms, `io.Copy` went on for 3 s, as long as a grandchild lived.
  With the `AfterFunc` it ended after 200 ms.
* **Set `WaitDelay` when the output goes to a buffer.** A child of the killed process can keep the pipe open.
  With a limit of 100 ms, `Run` came back after 3 s, and with `WaitDelay` of 200 ms after 0.3 s.
* **Close must reach the process also when closing the connection failed.** kopia returned early there.
* **Return what `Wait` says.** The exit status is the only sign that the output is complete.

All of this was run on Linux with Go 1.27 and `sh` in the place of `ffmpeg`. In the sketch, `cancel` belongs to
the `ctx` given to `CommandContext`.

Failure-mode check, for each `Start`: **which line waits, does every path reach it, and has the pipe been read
by then?**

Rust's `Child` is the same: dropping it neither ends the process nor waits for it.

## Give a wrapped ResponseWriter an Unwrap method [R:a-wrapped-writer-keeps-its-abilities]

> Written down from Commits traefik 98720726; tailscale 523b626a; gin c1d06e3, d75fcd4; mattermost 07d63e7f8; grafana bd45efac76 -- read 2026-12-23.

An embedded interface passes on only its own methods. `http.ResponseWriter` has three, and `Flush` and
`Hijack` are not among them.

```go
type recorder struct {
    http.ResponseWriter
    code int
}
func (r *recorder) WriteHeader(code int) { r.code = code; r.ResponseWriter.WriteHeader(code) }
func (r *recorder) Unwrap() http.ResponseWriter { return r.ResponseWriter }   // this line

err := http.NewResponseController(w).Flush()   // not: w.(http.Flusher)
```

On Go 1.27.5 the server's own writer was an `http.Flusher`, and the wrapper was not. The controller returned
`feature not supported` without `Unwrap`, and worked with it.

* **Write `Unwrap` in every wrapper that passes bytes straight on.** `http.ResponseController` follows it to
  the writer that can do the work.
* **A wrapper that holds bytes back needs its own `FlushError`**, which empties its buffer and then flushes the
  inner writer. With only `Unwrap` around a gzip writer, `Flush` returned no error, and the client got the
  gzip header without the line.
* **Call the controller in the handler, and check its error.** A type assertion does not look through
  `Unwrap`: it gave `false` for both wrappers.
* **Add a real `Flush` only where an older library asserts for it.** Do not claim a method that the inner
  writer does not have: a caller that sees it will use it.
* **Start `code` at 200.** A handler that only writes never calls `WriteHeader` on the wrapper, and the log
  then shows 0.
* **Test the whole chain**: send one flushed line through the real middleware, and read it before the handler
  ends.

Failure-mode check, for each wrapper: **what could the inner value do that this one cannot?**

## Join a host and a port with net.JoinHostPort, because an IPv6 address contains colons [R:an-address-is-joined-by-the-library]

> Written down from Commits weaviate aeaada8e; alertmanager f0be65e5; hugo 61e3122e; zed 7cca7bc6d -- read 2026-12-23.

```go
addr := host + ":" + port                 // "2001:db8::1:80"
net.Dial("tcp", addr)                     // address 2001:db8::1:80: too many colons in address

addr = net.JoinHostPort(host, port)       // "[2001:db8::1]:80"; "example.com:80" stays as it is
```

Both were run on Go 1.27. `url.Parse` refuses the first form as well, with `invalid port`.

* **Join with `net.JoinHostPort`, split with `net.SplitHostPort`.** For an address that is already a number
  use `netip.AddrPort`, whose `String` adds the brackets.
* **Keep the host without brackets inside the program.** `JoinHostPort` does not look for them:
  `[2001:db8::1]` becomes `[[2001:db8::1]]:80`. From a URL take `u.Hostname()` and `u.Port()`, not `u.Host`.
* **Put the result in `url.URL{Host: ...}`, not after `"http://"`.** With a zone, `fe80::1%eth0`, the joined
  text did not parse: `invalid URL escape`. `URL.String` writes the `%25` that it needs.
* **Say what happens when there is no port.** `SplitHostPort("example.com")` is an error, not a host with an
  empty port.
* **Look at text built for other programs**: a flag for `ssh`, a link in a page, a config file. No type
  checks them.
* **`go vet` reports `Sprintf("%s:%d", host, port)`** when the text goes to `net.Dial` in the same function. It
  said nothing for `host + ":80"`, or when another function made the call.
* **Put `::1` in the table of every test that has a host.**

Failure-mode check: **what does this line make of the host `::1`?**

## Read what arrives, up to a limit: a length in the input is only a claim [R:an-announced-length-is-a-claim]

> Written down from Commits go-redis ea914d1; pebble 0ce8e60f; pgx 83ffb3c; rclone efc8adb0e; go a5a336cda2 -- read 2026-12-23.

```go
buf := make([]byte, announced)          // wrong: two bytes reserve 60 MB, and a huge value panics
_, err := io.ReadFull(r, buf)

if announced > maxBody {                // right: refuse first
	return nil, errTooLong
}
var buf bytes.Buffer                    // then grow with what really arrives
if _, err := io.CopyN(&buf, r, int64(announced)); err != nil {
	return nil, fmt.Errorf("read body: %w", err)
}
```

* **Compare with a limit of your own before anything else**, in the unsigned type it came in.
* **Grow with the data.** A single `make` is fine for a small length, up to a megabyte for example.
* **A count is worse than a length.** One element in the input can be a hundred bytes in memory. Limit
  the count by the bytes that are left.
* **Never call `io.ReadAll` on something from outside without a limit.** For a request use
  `http.MaxBytesReader`, which reports the excess.
* **`io.LimitReader` cuts without an error.** Read one byte more than the limit, and refuse if you get it.
* **Limit what is unpacked, not what is packed**, and limit depth and the number of entries.
* **The other side is anyone**: a server you call, a file on the disk, a peer in the cluster.
* **Fuzz it.** `go test -fuzz` finds a panic in a decoder quickly.

Failure-mode check: **what is the most memory that ten bytes from outside can make this function use?**

The arithmetic is `[R:an-integer-conversion-wraps-silently]`. The Rust form is
`[R:bytes-from-outside-never-reach-a-panic]`.

## Return right after you write an error answer [R:an-error-answer-ends-the-handler]

> Written down from Commits VictoriaMetrics fe022ed79; vault 512398206, 6c9d585fe; prometheus c20c88e0d, 68d0d3eee; caddy c35ba558; syncthing 4dfb9d7c; gitea b6f15c794; mattermost d2a9819b2, 9d06c9de9; go e64f7ef03f -- read 2026-12-23.

`http.Error` writes the answer. It does not leave the handler.

```go
func remove(w http.ResponseWriter, r *http.Request) {
    id := r.URL.Query().Get("id")
    if id == "" {
        http.Error(w, "id is required", http.StatusBadRequest)   // no return
    }
    deleteUser(id)
    json.NewEncoder(w).Encode(map[string]string{"status": "deleted"})
}
```

On Go 1.27.5 the client got status 400, and the body held both `id is required` and
`{"status":"deleted"}`. The delete had run. The compiler and `go vet` said nothing.

* **Let handlers return an error, and write it in one place.** Nobody can then write an error and go on:

```go
type Handler func(w http.ResponseWriter, r *http.Request) error

func (h Handler) ServeHTTP(w http.ResponseWriter, r *http.Request) {
    if err := h(w, r); err != nil { writeError(w, err) }   // the only http.Error in the program
}
```

* **After the first byte of the body it is too late for a status.** The error text went out behind half a
  JSON document, with status 200. Build the body first, or end the connection with
  `panic(http.ErrAbortHandler)`.
* **Turn on `errcheck`**, which golangci-lint does by default. If such a handler calls `badRequest("id")`
  and forgets the `return`, the lost error is reported.
* **Forbid `http.Error` elsewhere** with `forbidigo`, once the program has that one place.
* **The same holds for a helper that sets a field**, such as mattermost's `c.Err`. Setting it stops nothing.
* **Test the refusal by its effect**: assert that the work did not happen, not only that the status is 400.

Failure-mode check, for each line that writes an error: **what is the next line that runs?**

An error that is lost, not answered twice, is `[R:every-error-is-checked-and-wrapped]`.

## An HTTP client has a timeout, a response body is always closed, and the status code is checked [R:an-http-call-has-a-timeout-and-closes-its-body]

> Written down from Commits go 1179cfc9b4 -- read 2026-12-23, for what was added that day.

```go
var client = &http.Client{Timeout: 10 * time.Second}   // one client, reused

req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
if err != nil { return err }
resp, err := client.Do(req)
if err != nil { return fmt.Errorf("get %s: %w", url, err) }
defer resp.Body.Close()
if resp.StatusCode != http.StatusOK {
    return fmt.Errorf("get %s: status %d", url, resp.StatusCode)
}
```

* **No default client.** `http.Get`, `http.Post` and `http.DefaultClient` have no timeout.
  Build one `http.Client` with `Timeout`, reuse it (it pools connections), and pass a context
  for per-call deadlines (`[R:a-context-is-passed-and-honoured]`).
* **Close every body**, on every path where `err == nil` — including error statuses.
  A connection is used again only when its body was read to the end. On Go 1.27 `Close` reads a rest of
  up to 256 KB by itself (1179cfc9b4). Read it yourself (`io.Copy(io.Discard, resp.Body)`) where the rest
  can be larger, or where the program is built with an older Go.
  `bodyclose` in golangci-lint reports a body never closed.
* **A status code is not an error.** `client.Do` returns `err == nil` for a 404 or a 503; check
  the status before decoding, and bound what you read (`io.LimitReader`).
* **A server sets its timeouts**: an `http.Server` with `ReadHeaderTimeout` at least, plus
  `ReadTimeout`, `WriteTimeout` and `IdleTimeout` as the handlers allow, and
  `http.MaxBytesReader` on request bodies. `gosec`'s `G112`/`G114` report the bare
  `ListenAndServe`.

Failure-mode check, for every request: **if the peer never answers, how long does this wait, and
does the connection come back to the pool?**

## A struct `encoding/json` filled in is not a validated value: missing fields are zero, and unknown ones are ignored [R:decoded-json-is-not-validated]

> Written down from Commits gvisor ed38782b2; VictoriaMetrics baa1c24b3; gitea a25081f38 -- read 2026-12-23, for what was added that day.

`encoding/json` fills in whatever it recognises and leaves everything else alone. A nil error
means the JSON parsed; it does not mean the value is complete or correct.

```go
dec := json.NewDecoder(io.LimitReader(r.Body, 1<<20))
dec.DisallowUnknownFields()          // a misspelt key is an error, not silence
var in createUserRequest
if err := dec.Decode(&in); err != nil { return badRequest(err) }
req, err := in.parse()               // required fields, ranges, domain types
```

* **Absent is zero.** A missing `"age"` leaves `Age == 0`, indistinguishable from a real zero.
  Where absence matters, decode into a pointer or a wrapper type and check it, then convert to
  the domain type (`[R:parse-dont-validate]`).
* **Unknown fields are ignored** unless `DisallowUnknownFields` is set — a typo in a config key
  is silently the default.
* **Keys match case-insensitively**: `{"ADMIN": true}` fills a field tagged `admin`, which
  matters when one component decodes and another inspects the raw bytes.
* **Numbers into `any` become `float64`**, which loses integers above 2^53
  (`[R:a-number-is-not-an-integer]`); use `dec.UseNumber()`, or decode into typed fields.
  Money never passes through a float (`[R:money-is-not-a-float]`).
* **`omitempty` leaves out a real zero.** `0`, `false` and `""` vanish from the output, and the reader cannot
  tell them from "not set". Use it only where zero means nothing, or on a pointer. `json:"omitempty"`
  without the comma gives the field the name `omitempty`, and `go vet` does not object.
* **`Decode` reads one value and stops.** `{"a":1}{"a":2}` is no error. Call `dec.Token()` after it and expect
  `io.EOF`. Of two equal keys the last one wins, also with no error.
* **Bound the input** with `io.LimitReader` or `http.MaxBytesReader`.
* **Wire structs and domain types are separate**: the struct mirrors the JSON; a `parse` method
  turns it into types that cannot hold the invalid states
  (`[R:a-response-is-unknown-until-parsed]` is the TypeScript form).

Failure-mode check, for every decoded input: **what does this code do with a request that omits
a required field, or spells it wrong?**

## What can be clicked is a button, a link or an input, never a div with a handler [R:a-control-is-a-native-element]

> Partly held by lint:relearn/click-on-text + lint:jsx-a11y/no-static-element-interactions + pack-test:page/click-on-text where the controls pack is installed; a page or a state that no test opens, and one handler on a parent for text and controls is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits govuk-frontend 904cbcd03; base-ui 01ba3f56, 63be369c -- read 2026-12-23, for what was added that day; extended from commits next.js 7d4d709587, 1a3f950777; react-router 97c02f1c; react-spectrum 3ee3fd8dd; directus a7c16ca97, read 2026-12-23.

```html
<button type="button" class="quiet">Cancel</button>   <!-- does something here -->
<a href="/orders/1823">Order 1823</a>                  <!-- goes somewhere -->
```

A native element brings focus, Enter and Space, a name for screen readers, the disabled state and its
look in high-contrast mode. `role="button"` brings only the announcement, which is then untrue.

* **A button acts and a link goes.** If it can be opened in a new tab, it is an `<a href>`. A link with no
  `href`, or with `href="#"`, is a button in disguise.
* **A script that handles a link leaves the other clicks alone.** Return early if `ctrlKey`, `metaKey`,
  `shiftKey` or `altKey` is set, if `button` is not 0, or if the link has a `target`. Otherwise Ctrl+click
  opens no new tab. Next.js, React Router, React Spectrum and Directus each had to add a part of this.
* **Write the type on every button.** Inside a form the default is `submit`, so "Cancel" saves.
* **Use what the browser has**: `<details>` to unfold, `<dialog>` for a dialog, `<select>`, and
  `<input type="date">`. Each is hard to rebuild completely.
* **Restyle the native element** rather than replace it: `appearance: none`, or `accent-color`.
* **An icon alone needs a name**: `aria-label="Delete order 1823"`. "Delete" twenty times is no help.
* **The first rule of ARIA is not to use it** where an element does the job. Wrong ARIA is worse than
  none.
* **Set an ARIA attribute only where the role allows it.** `aria-expanded` on a radio button and
  `aria-orientation` on a `group` are ignored or misread. axe reports them. GOV.UK and Base UI had to
  take such attributes out again.
* **Never put one control in another**, such as a button inside a link.

Failure-mode check: **unplug the mouse. Can everything still be reached, seen and pressed?**

## Use start and end, not left and right [R:a-layout-follows-the-text-direction]

> Written down from Commits bootstrap 6258ed42f, a221626eb; base-ui 8db1aa95e; zag 4cdd554b8; ariakit 1bfcecc8; carbon 1821bd5c7 -- read 2026-12-23.

With `dir="rtl"` text and flex rows turn round by themselves. `left` and `right` do not.

```css
.badge { position: absolute; inset-inline-end: 0; margin-inline-start: 8px; }
.icon-next:dir(rtl) { scale: -1 1; }
```

```js
const rtl = getComputedStyle(list).direction === "rtl";
const nextKey = rtl ? "ArrowLeft" : "ArrowRight";
```

In a bar 400 pixels wide with `dir="rtl"`, `right: 0` put the badge at 380 and `inset-inline-end: 0` at 0.

* **Write `inline-start` and `inline-end`** for margin, padding, border and inset, and `text-align: start`.
* **Swap the left and right arrow keys in a horizontal list or a grid.** Up and down stay. In a vertical menu
  only the keys that open and close a submenu change sides.
* **Read the direction from the element**, not from `document.dir`. That was empty while the element was
  `rtl` through its parent.
* **Mirror an icon that points along the text**, such as next or back. Leave a clock, a tick and a logo alone.
* **Expect `scrollLeft` below zero.** It is 0 at the right edge and went to -50, and setting 50 did nothing.
* **State `dir` beside `lang` on `<html>`**, and `dir="auto"` on text that a user wrote.
* **Look at the page once with `dir="rtl"`**, and go through it with the arrow keys.

Failure-mode check: **with `dir="rtl"` on the page, is anything still on the side where it was?**

This was measured in Edge 159.

## The page works at 320 pixels wide and at 400% zoom, and only wide content scrolls sideways [R:a-layout-holds-at-320-pixels]

> Partly held by pack-test:page/too-wide + lint:relearn/track-can-shrink + lint:relearn/no-fixed-width where the controls pack is installed; a page or a state that no test opens is held by this instruction alone, and without the pack so is the whole rule.

```css
.layout { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1rem; }
.layout > * { min-width: 0; }
.scroll { overflow-x: auto; }        /* around a wide table or code, never around the page */
```

A window 1280 pixels wide at 400% zoom is 320 pixels wide to the page. One rule serves both phones and
people who enlarge.

* **`min-width: auto` is the surprise.** A flex or grid item is never narrower than its longest word or
  its `<pre>`, whatever `overflow` its child has.
* **Let long words break**: `overflow-wrap: anywhere` for addresses, hashes and file names.
* **Limit, and do not fix**: `max-width: 70ch`, `width: min(100%, 60rem)`. Leave the height to the content.
* **Sizes in `rem`** follow the reader's font size, and `px` does not. Never set the root in `px`.
* **Start with the narrow layout**, and add columns with `min-width` queries, or without any:
  `repeat(auto-fit, minmax(min(16rem, 100%), 1fr))`.
* **A component that is used in several places asks its container**, with `@container`, and not the window.
* **Use `dvh`, not `vh`**, for full height on phones, where the address bar comes and goes.
* **Test with the longest real text**, and with a German translation.

Failure-mode check: **at 320 pixels, does the page itself scroll sideways?**

## Dark mode, reduced motion and font size come from the reader's settings [R:a-page-follows-the-readers-settings]

> Partly held by lint:relearn/motion-is-asked-for + pack-test:page/still-moving + pack-test:page/one-theme where the controls pack is installed; forced colours, print and larger text, and a page that no test opens is held by this instruction alone, and without the pack so is the whole rule.

```css
:root { color-scheme: light dark; --page: light-dark(#fff, #16181d); --text: light-dark(#1b1e24, #e8eaee); }
body { background: var(--page); color: var(--text); }

@media (prefers-reduced-motion: no-preference) { .panel { transition: transform 200ms; } }
```

* **State `color-scheme`.** It turns the scrollbars, form fields and default colours as well. Without it a
  dark page has white inputs.
* **Always set text and background together.** With only one of them set, somebody's default makes the
  other the same colour.
* **Name colours by their job**, so that a theme is one set of values. A button that overrides the choice
  sets `color-scheme` on the root, and remembers it.
* **Add motion where it is welcome** and do not remove it where it is not. What someone forgets is then
  still.
* **Nothing moves by itself for more than five seconds** without a way to stop it, and nothing flashes more
  than three times a second.
* **Leave the root font size alone.** `html { font-size: 62.5% }` or a size in `px` changes or ignores what
  the reader chose.
* **Support `forced-colors`** by using real borders and native controls. Backgrounds and shadows vanish
  there. Give a shape made of colour a `border: 1px solid transparent`. It is invisible normally, and turned
  black in Edge with forced colours on (material-ui 3f1a6109bc; bootstrap cdfbb05c3 does it with `outline`).
* **Give a report a print style**: black on white, no navigation, and `break-inside: avoid` on tables and
  figures.

Failure-mode check: **with the system on dark, large text and no motion, does the page look intended?**

## Every page states its doctype, language, encoding, viewport and title [R:a-page-starts-with-five-lines]

> Partly held by lint:relearn/page-start + pack-test:page/start where the controls pack is installed; a `lang` or a title that is present and wrong is held by this instruction alone, and without the pack so is the whole rule.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Orders, September 2026 -- Example Ltd</title>
</head>
```

| Without it | What happens |
|---|---|
| doctype | quirks mode: other box sizes and line heights than the ones you tested |
| `lang` | the wrong voice reads it, and the wrong hyphenation and translation are offered |
| `charset`, within the first 1024 bytes | "caf&#233;" can become two wrong characters |
| `viewport` | a phone draws a page about 980 pixels wide and shrinks it |
| `title` | the tab, the bookmark and the search result have no name |

* **Put the particular part of the title first.** A tab shows about twenty characters.
* **Never add `user-scalable=no` or `maximum-scale=1`.** It takes zooming from those who need it.
* **Mark a passage in another language** with its own `lang`.
* **Send the encoding in the header as well**: `Content-Type: text/html; charset=utf-8`.
* **Generated reports are pages too.** They are the ones that usually lack these lines, since nobody opens
  them on a phone before sending them.

Failure-mode check, for each template: **do these five come from one shared place, or from memory?**

## A page names the sources it may load and run, so that injected code does nothing [R:a-page-states-what-it-may-load]

> Partly held by lint:relearn/inline-script + lint:require-sri + pack-test:html/csp.mjs where the controls pack is installed; a page whose header no test reads, and an allowed host that serves what an attacker wants is held by this instruction alone, and without the pack so is the whole rule.

```http
Content-Security-Policy: default-src 'self'; script-src 'self'; object-src 'none';
  base-uri 'none'; frame-ancestors 'none'; form-action 'self'
```

This is the second defence. The first is that text never becomes markup
(`[R:text-never-becomes-html]`, and a template engine that escapes by default).

* **Never add `'unsafe-inline'` for scripts.** It allows exactly what an attacker inserts. Use files, or
  a new nonce for each response, or a hash.
* **So write no `onclick=".."` and no `javascript:` address.** Neither works under a policy that helps.
* **Start with `Content-Security-Policy-Report-Only`**, read the reports, then enforce.
* **Send it as a header.** In a `<meta>` tag it works too, but not for `frame-ancestors`, and not for what
  comes before the tag.
* **Host libraries yourself**, at a fixed version. A script from elsewhere needs `integrity` and
  `crossorigin`, and then cannot change unnoticed.
* **Load scripts with `defer`** or as modules, so that they wait for the page and do not hold it up.
* **Send `X-Content-Type-Options: nosniff`** and a `Referrer-Policy`.
* **A report made to be sent as one file loads nothing.** Embed its styles and images, so that it opens
  offline and tells nobody that it was opened.

Failure-mode check: **if an attacker could add one tag to this page, what would it be able to do?**

## Data goes in a real table with header cells, and a layout never does [R:a-table-holds-data-and-names-its-headers]

> Partly held by lint:relearn/table-headers + pack-test:page/figures-without-a-table where the controls pack is installed; `scope="col"` where `row` was meant, and figures with elements inside the cells is held by this instruction alone, and without the pack so is the whole rule.

```html
<table>
  <caption>Orders by month, 2026</caption>
  <thead><tr><th scope="col">Month</th><th scope="col">Orders</th></tr></thead>
  <tbody><tr><th scope="row">September</th><td>1,900</td></tr></tbody>
</table>
```

* **`<th>` with `scope`** for the headers of columns *and* rows. Each number is then announced with both.
* **A `<caption>` names the table**, and says the unit and the date.
* **Align numbers to the right**, with `font-variant-numeric: tabular-nums`, one number of decimals per
  column, and the unit in the header.
* **Say "none" and "not measured" differently.** An empty cell could be either
  (`[R:no-sentinel-values]`).
* **Let a wide table scroll within its own box**, which can take focus (`tabindex="0"`) and has a name, so
  that a keyboard can scroll it. Do not turn rows into cards with `display: block`: some browsers then no
  longer treat it as a table.
* **Keep the header in view** in a long one: `position: sticky; top: 0`, with a background.
* **A sortable column has a `<button>` in its header**, and `aria-sort` on the `<th>`.
* **Offer the data as a file** if anyone will compute with it.

Failure-mode check, for one cell in the middle: **read alone, does it still say which row and column it
belongs to?**

## An id names one element, and every reference to it finds that element [R:an-id-names-one-element-that-exists]

> Partly held by lint:no-dup-id + lint:no-missing-references + pack-test:page/points-at-nothing where the controls pack is installed; a reference to the wrong element that does exist, and a target inside a shadow root is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits base-ui d6ffbb02e; radix primitives c5cb4274, 63eab8e4, e6d30467; material-ui 0221d1785; govuk-frontend acdaa1f1b; gitea 4ea8f33ae; bootstrap b0cc69c62 -- read 2026-12-23.

A reference by `id` is a pointer. HTML reports neither a second target nor a missing one.

```html
<label for="email">Work</label>    <input id="email">
<label for="email">Private</label> <input id="email">   <!-- a click on "Private" goes to the first -->

<input id="phone" aria-describedby="phone-error">        <!-- no such element: nothing is read out -->
```

* **Make the `id` from something unique**: the record's key, or the framework's own function, such as
  `useId` in React. A component that writes `id="email"` can be used only once in a page.
* **Render the reference and its target together.** When the error text goes away, the `aria-describedby`
  goes too.
* **Set `aria-controls` and `aria-labelledby` only while the target is in the page.** A closed dialog that is
  not rendered has no `id` to point to. Radix and Base UI both had this one.
* **Copying a template copies its `id`s.** Give each copy new ones.
* **An `id` does not cross a shadow root.** Keep the label and the field on one side.
* **Check it with a tool.** `html-validate` has `no-dup-id` and `no-missing-references`. axe has
  `aria-valid-attr-value`, and it sees what a script has rendered.

Failure-mode check: **if this component is in the page twice, whose label is it?**

Names for fields are `[R:every-field-has-a-label]`.

## Every image has an alt text for its purpose, or an empty one, and states its size [R:an-image-says-what-it-is-for]

> Partly held by lint:relearn/image-text + lint:jsx-a11y/alt-text where the controls pack is installed; whether the text tells the reader what the image is for is held by this instruction alone, and without the pack so is the whole rule.

```html
<img src="q3.svg" alt="Orders rose from 1,200 in July to 1,900 in September" width="640" height="360">
<img src="divider.svg" alt="" width="640" height="8">
```

* **Write what it tells the reader.** For a chart that is the finding and not "a bar chart". The numbers
  belong in a table nearby.
* **Decoration has `alt=""`**, which says "skip this". Leaving the attribute out says nothing, and the
  file name may be read instead.
* **An image that is a link or a button is named by what it does**: "Search", not "magnifying glass".
* **Do not repeat the caption.** If the text beside it says everything, the alt text is empty.
* **State `width` and `height`.** The browser keeps the space free, and with `height: auto` in the CSS the
  image still scales.
* **An inline `<svg>` that means something** needs `role="img"` and an `aria-label`. One that does not
  gets `aria-hidden="true"`.
* **No text inside images.** It cannot be searched, translated, enlarged or read aloud.
* **Load what is far down with `loading="lazy"`**, and never the first large image.

Failure-mode check, for each image: **if it did not load, what would the reader miss?**

## Text has enough contrast, and nothing is said by colour alone [R:colour-is-never-the-only-signal]

| What | Least contrast with its background |
|---|---|
| Text | 4.5 : 1 |
| Large text: 24 px, or 18.7 px bold | 3 : 1 |
| Borders of inputs, icons, focus rings, lines in a chart | 3 : 1 |

* **Compute the ratio and do not judge by eye.** The browser's developer tools show it in the colour
  picker, and `axe` or Lighthouse check a whole page.
* **Check every state**: hover, visited, disabled, selected, placeholder, and text over an image.
* **Check both themes.** A colour that works on white often fails on black.
* **Add a second sign**: a word, an icon, a shape, a dash pattern. "Failed" in red, not only red. Links
  within text are underlined.
* **Label the lines of a chart directly** rather than through a legend of colours.
* **Name colours by their job**, `--text-muted` and `--danger`, in one place. The pair of text and
  background is then checked once and not on each page.
* **Look at it in grey.** Print it, or use the developer tools to emulate colour blindness.

Failure-mode check: **on a black-and-white print, which information is gone?**

## Every input has a visible label tied to it, and an error that says what to do [R:every-field-has-a-label]

> Partly held by lint:relearn/field-label + lint:jsx-a11y/control-has-associated-label + pack-test:axe/label where the controls pack is installed; whether the label's words are right, and an error message tied to no field is held by this instruction alone, and without the pack so is the whole rule.

```html
<label for="email">Email</label>
<input id="email" name="email" type="email" autocomplete="email" required
       aria-describedby="email-error">
<p id="email-error">Enter an address such as name@example.com</p>
```

* **Connect them** with `for` and `id`, or put the input inside the label. A click on the text then puts
  the cursor in the field, which is a quick test.
* **A placeholder is an example**, not a label. It disappears when it is needed, and is usually too pale.
* **Give the field its `name`.** Without one it is not submitted, and nothing reports it.
* **Choose the type and `autocomplete`.** They decide the keyboard on a phone, the browser's own check and
  whether a password manager works. Never block pasting.
* **Put the error beside the field, in words that help**, connect it with `aria-describedby`, and set
  `aria-invalid="true"`. A red border says nothing to many people.
* **Keep what was typed** when the form comes back with an error.
* **Group radio buttons** in a `<fieldset>` with a `<legend>`, which asks the question.
* **The browser's check is a courtesy.** Anyone can send the request without it, so the server decides
  (`[R:a-request-is-parsed-before-the-handler]`).

Failure-mode check, for each input: **does a click on its label put the cursor in it?**

## Keyboard focus is always visible, follows the reading order, and returns where it came from [R:focus-is-seen-and-comes-back]

> Partly held by pack-test:page/focus-not-seen + pack-test:dialog/focus-does-not-come-back + lint:declaration-property-value-disallowed-list where the controls pack is installed; where the focus goes after a deletion, and a page or a dialog that no test opens is held by this instruction alone, and without the pack so is the whole rule.

```css
:focus-visible { outline: 3px solid var(--focus); outline-offset: 2px; }
```

* **Never write `outline: none` without a replacement** as visible as the original. `:focus-visible` shows
  it to keyboard users and not on each click.
* **Only `tabindex="0"` and `"-1"`.** A positive number jumps ahead of everything else on the page. The
  order comes from the source.
* **Use `<dialog>` with `showModal()`.** It handles focus, Escape, and the page behind, which can then
  not be reached. A `<div>` with a high `z-index` does none of that.
* **When content changes, move the focus or announce it.** After a page change in a single-page app, focus
  the new heading. After something is deleted, focus its neighbour, since focus otherwise falls back to
  the beginning. For a message use `role="status"`, which has to be in the page before its text.
* **Announce the failure too.** A progress bar in carbon went on saying "Loading" after an error (96e76ffe4).
  Put every end state through the same `role="status"` element, also "no results" (material-ui e50ce16b06).
* **Do not hide the focused element** under a fixed header: `scroll-padding-top`.
* **Hide things completely**: `hidden`, `display: none` or `inert`, and move the focus out first
  (`[R:focus-moves-out-before-a-part-is-hidden]`). With `opacity: 0` they can still be
  reached with Tab.
* **Make targets at least 24 by 24 pixels**, better 44 on a touch screen.

Failure-mode check: **press Tab from top to bottom. Is it clear at every moment where you are?**

## Move the focus out before you hide a part, and undo the hiding once [R:focus-moves-out-before-a-part-is-hidden]

> Written down from Commits carbon 3579befd4; focus-trap b6ea4b5; base-ui 9dd3b0d48; angular components a4e2b32cf; floating-ui c9f19ece; react-spectrum c4c32e755; zag 44445ae6b; headlessui 07c9f1f -- read 2026-12-23.

A dialog makes the page behind it unreachable. The order of the steps decides where the user is afterwards.

```js
function open() {
  opener = document.activeElement;
  dialog.hidden = false;
  dialog.querySelector("button").focus();   // 1. the focus goes in
  page.inert = true;                        // 2. then the page goes away
}
function close() {
  page.inert = false;                       // 1. first the page comes back
  opener.focus();                           // 2. then the focus can go there
  dialog.hidden = true;
}
```

In Edge 159 `inert` around the focused button threw the focus to `<body>`. `focus()` on a button in an inert
part did nothing at all. With `aria-hidden` the focus stayed, and the browser wrote `Blocked aria-hidden on an
element because its descendant retained focus`.

* **Use `<dialog>` and `showModal()` first.** It does this itself (`[R:focus-is-seen-and-comes-back]`).
* **Prefer `inert` to `aria-hidden`** for the page behind. `aria-hidden` leaves the Tab key working there.
* **Count the layers.** With one flag for two dialogs, closing the inner one gave the page back while the outer
  one was open. Keep a counter or a stack.
* **Undo in one place, on every way out**: closed, removed from the page, an error, a change of page.
* **Restore what was there.** A part that was `inert` before you came stays so.
* **Leave messages reachable.** Do not make a `role="status"` element inert with the rest.

Failure-mode check: **at the moment this part is hidden, where is the focus, and who takes the mark off?**

## Headings and landmarks describe the page's structure, and are never chosen for their size [R:headings-and-landmarks-are-the-outline]

> Partly held by lint:relearn/outline + lint:heading-level + pack-test:page/looks-like-a-heading where the controls pack is installed; a false heading no larger than the text, and a page that no test opens is held by this instruction alone, and without the pack so is the whole rule.

Sighted readers skim. Screen-reader users do the same with a key that jumps from heading to heading,
and that works only if the headings are real.

* **One `<h1>`, and no level skipped on the way down.** Read the headings alone: they should make a table
  of contents.
* **Set the size in CSS.** A heading that is too large needs a style, not another level.
* **Use the landmarks**: `<header>`, `<nav>`, one `<main>`, `<aside>`, `<footer>`. Name two of a kind with
  `aria-label`.
* **Begin with a link to the content** where a long navigation comes first.
* **A list is a `<ul>` or `<ol>`.** It is announced with its length.
* **Put things in reading order in the source.** `order` and grid placement move what is seen, and
  neither the keyboard nor a screen reader follows.
* **Mind the parser.** It repairs without telling you: a `<div>` inside a `<p>` ends the paragraph, and a
  `<table>` gets a `<tbody>`. A selector or a script then finds another tree than the one written. Run a
  validator in the build.
* **Give each heading an `id`** in a long document, so that a section can be linked.

Failure-mode check: **with every style removed, is the page still in order and easy to skim?**

## Style with single classes in ordered layers, and never win an argument with !important [R:specificity-stays-flat-with-layers]

> Partly held by lint:relearn/in-a-layer + lint:selector-max-id + lint:declaration-no-important where the controls pack is installed; a pseudo-class or an attribute added only for its weight, and styles set by a script is held by this instruction alone, and without the pack so is the whole rule.

```css
@layer reset, base, components, utilities;
@layer base       { a { color: var(--link); } }
@layer components { .card { padding: 1rem; } }
```

With layers, the order in the first line decides, and the selector's weight counts only within a layer.

* **Declare the order once, at the top.** A later layer wins.
* **What is in no layer wins over all of them.** Put a library's CSS in a layer when you import it,
  `@import url("lib.css") layer(vendor);`, and your own code overrides it without effort.
* **`!important` turns the order around**, so the earliest layer wins and unlayered code loses. It is for
  what must never be overridden, such as `[hidden]`, and for nothing else.
* **One class per rule.** No IDs, no `div.card > ul li a`. Such a selector fixes the HTML in place as well.
* **Use `:where(..)`** for defaults: it adds no weight. `:is(..)` and `:not(..)` take that of their
  heaviest argument.
* **Values that repeat are custom properties**: colours, spaces, sizes, layers of `z-index`. A misspelled
  name is no error. The property then behaves as if unset, so let a linter check them.
* **Delete styles with the thing they styled.** Keep both in one place, so that this is possible.

Failure-mode check, for each new rule: **what must the next person write to override this?**

## When a redirect leaves the origin, leave the credentials behind [R:a-credential-stays-with-its-origin]

> Written down from Commits undici 874a2794; reqwest 03db63a; go 6783377295; aiohttp 8b10afd4, 420599a8; urllib3 adb358f, 01cd60b -- in JavaScript, Rust, Go and Python -- read 2026-12-23.

A client that follows redirects sends your headers to an address that a server chose. Most clients
remove `Authorization` and `Cookie`. None of these removes a header with a name of your own.

What the second server received, after a redirect to another port of the same host:

| Client | `Authorization`, `Cookie` | `X-Api-Key` |
|---|---|---|
| Node 24 `fetch`, undici 8, axios 1.23, got 16, reqwest 0.13, curl 8.18 | removed | **sent** |
| requests 2.34, urllib3 2.8, aiohttp 3.14, httpx 0.29 when told to follow | removed | **sent** |
| Go 1.27 `net/http`, Python 3.14 `urllib.request`, node-fetch 3.3 | **sent** | **sent** |

* **Turn redirects off for calls that carry a secret.** An API seldom needs them: `redirect: 'manual'`,
  `CheckRedirect` with `http.ErrUseLastResponse`, `Policy::none()`, `allow_redirects=False`. Treat a
  3xx as an answer to look at.
* **If you must follow, compare the origin: scheme, host and port.** The same host on another port, or
  `http` after `https`, is another origin. aiohttp and reqwest had each missed one of them. Go compares
  the host name only, and lets a subdomain count as the same.
* **Once removed, keep it removed.** Go brought the header back at the second redirect in a chain.
* **Prefer `Authorization` to a header of your own**, since clients know to remove it.
* **Name your own headers where the client lets you**: `stripHeadersOnCrossOriginRedirect` in undici's
  redirect interceptor, `sensitiveHeaders` in axios. `set_sensitive` in reqwest only hides a value from logs.
* **Compare names without regard to case**, and in every form in which headers can be given.
* **Remember what is not a header**: a key in the URL, a client certificate, the proxy's password. After a
  307 or 308 the body is sent again, to the new origin too.
* **Test with two local servers on two ports**, and print what the second one received.

Failure-mode check: **if this server answered with a redirect to a host of its choice, which secret
would arrive there?**

The proxy form of "who am I talking to" is `[R:a-forwarded-address-is-a-claim]`.

## Allow named origins to read your answers, and never mistake CORS for access control [R:a-cross-origin-grant-names-its-origins]

A browser already refuses to let one site read another's answers. CORS headers *remove* that
protection for the sites they name.

* **List the origins**, complete with scheme and port, in the configuration. Compare whole strings:
  `ends_with("example.com")` accepts `evilexample.com`.
* **Never echo the request's `Origin` with `Access-Control-Allow-Credentials: true`.** The standard
  forbids `*` there, and echoing is the same thing in disguise.
* **`*` is right for public data** read without cookies or tokens, and only there.
* **Send `Vary: Origin`** when the answer depends on it, or a cache gives one site's permission to
  another.
* **It stops reading and not sending.** A simple POST from another site still arrives and still acts.
  That needs the protection in `[R:a-get-changes-nothing]`.
* **It binds browsers only.** Any other program ignores it, so every request is still authenticated
  and authorised.
* **Do not allow `null`**, which sandboxed frames and local files send.
* **Serve the page and the API from one origin where possible.** Then none of this is needed.

Failure-mode check, for each allowed origin: **if that site were taken over tomorrow, what could it
read as my users?**

## Headers such as X-Forwarded-For are claims, believed only when your own proxy wrote them [R:a-forwarded-address-is-a-claim]

> Written down from Commits hono 41adbf5 -- read 2026-12-23, for what was added that day.

A header is text from whoever is at the other end. `X-Forwarded-For: 127.0.0.1` costs an attacker
nothing, and defeats an allowlist that believes it.

* **Trust it only if the connection itself comes from your proxy.** Compare the peer's address with a
  configured list, and ignore the header otherwise.
* **Count from the right.** Each proxy appends the address that it saw, so with one trusted proxy the
  last entry is true and everything before it is a claim. The first entry is the easiest to forge. Hono
  took the first one behind an AWS load balancer, which appends.
* **Have the proxy overwrite the header, not append**, where it is the only one, and make sure that
  the service cannot be reached around it.
* **Make the two different types**: `PeerAddr` from the socket, `ClientAddr` from a function that has
  checked the peer. Rate limits and logs take the second.
* **Build links from a configured address, never from `Host`.** A password-reset mail built from it
  sends the token to whoever wrote the header.
* **An address is not an identity.** Many users share one, and one user has many. It is good for
  limits, and not for access.
* **A header that carries a user name from an identity proxy** is the same claim with more at stake.
  Verify the signed form that the proxy offers. The proxy's own part is
  `[R:a-proxy-removes-the-headers-it-sets]`.

Failure-mode check, for each header read: **what happens if I send it myself with curl?**

## GET and HEAD change nothing, because browsers, caches and crawlers send them unasked [R:a-get-changes-nothing]

A GET is a question. Mail scanners open the links in a message, chat programs fetch a preview, browsers
load what they expect to be clicked, and any page can put your address in an `<img>`. None of them
means to act.

* **Every change is a POST, PUT, PATCH or DELETE.** A link in a mail opens a page with a button, and
  the button sends the POST.
* **A cookie travels with another site's request**, unless it is `SameSite=Lax` or `Strict`. `Lax` still
  sends it with a GET that opens the page, so a GET that acts has no protection at all.
* **For cookie sessions, protect the other methods too**: `SameSite`, and a check of `Origin` or a
  token. A plain form cannot send a JSON content type, so checking that type also helps.
* **Keep secrets out of the address.** It is stored in history, logs and `Referer`. A one-time token
  in a link is used once, soon, and by a POST.
* **Counting and logging are fine.** The client did not ask for them and is not answerable for them.
* **State what may be cached.** An answer about one user carries `Cache-Control: private` or `no-store`.
* **A search too large for an address may be a POST**, documented as one that changes nothing.

Failure-mode check, for each GET route: **if a robot opens it a thousand times tonight, what is
different tomorrow?**

## A handler is dropped at its next await when the client disconnects, so a change that must finish runs in its own task [R:a-handler-stops-when-its-client-leaves]

```rust
async fn pay(State(app): State<App>, Json(order): Json<PayOrder>) -> Result<Json<Paid>, ApiError> {
    let paid = app.tasks.spawn(charge_and_record(app.orders, order)).await??;
    Ok(Json(paid))
}
```

A user who closes the tab, a phone that changes network and a proxy that gives up all do this. It
happens every day, and never in a test with a patient client.

* **Give what must finish its own task**, and let the handler wait for that. Dropping the handler then
  drops the wait and not the work. The task has an owner, here a `TaskTracker`, so that shutdown waits
  for it (`[R:a-spawned-task-has-an-owner]`).
* **One database transaction needs no task.** Dropped before its commit, it rolls back.
* **Two systems do.** Better still, record the intention first and let a worker carry it out, which
  survives a crash as well.
* **For a pure read, being dropped is a gain**: the work stops when nobody wants the answer.
* **A `TimeoutLayer` drops in the same way**, so a limit on requests makes this more frequent.
* **The client does not know what happened.** It will ask again (`[R:a-retried-request-acts-once]`).

It is the general rule `[R:a-dropped-future-stops-at-its-await]`, with a stranger holding the switch.

Failure-mode check, for each `.await` in a handler that changes something: **if the client leaves here,
who finishes?**

## Every list has a largest page from its first version, and continues from the last item seen [R:a-list-comes-in-pages]

```json
{ "items": [ ], "next": "b3JkZXJzOjE4MjM" }
```

A limit is easy to have from the beginning and hard to add. A client that has always received
everything takes the first page for everything, and reports nothing.

* **Set a default and a maximum**, and document what a larger request gets: the maximum or a 422. Parse
  it into a type that cannot hold more.
* **Continue from the last item**: `WHERE (created_at, id) < (?, ?) ORDER BY created_at DESC, id DESC`
  with a `LIMIT`. An offset counts rows again on each page, and shifts when one is added or removed.
* **Order by something unique**, with the ID last (`[R:rows-have-no-order-unless-asked]`).
* **Make the cursor opaque**, and check it like any other input. A client that builds its own has
  fixed your schema.
* **Return an object, never a bare array.** An array has no place for `next`.
* **End with an absent `next`**, not with a short page. A page can be short because rows were filtered
  out.
* **Leave out the total** unless someone needs it. Counting can cost more than the page.
* **Page inside the server too.** A handler that loads all rows and then cuts has saved only the
  network.

Failure-mode check, for each list: **with a million rows, what does this request read, and what does
it send?**

## A server on localhost checks Host and Origin, because every web page can reach it [R:a-local-server-checks-host-and-origin]

> Written down from Commits vite bd896fb5f; next.js 7985900ab7; playwright 40d39ac89; deno 85a2842c6 -- read 2026-12-23; the Fetch standard, on when Origin is sent.

"It only listens on 127.0.0.1" keeps other machines out. The browser is on this machine, and it runs the
code of every site you visit.

```js
const HOSTS = new Set(["localhost:5173", "127.0.0.1:5173"]);
const ORIGINS = new Set([...HOSTS].map((h) => `http://${h}`));
const own = (req) => HOSTS.has(req.headers.host)
  && (req.headers.origin === undefined || ORIGINS.has(req.headers.origin));

server.on("request", (req, res) => { if (!own(req)) { res.writeHead(403).end(); return; } serve(req, res); });
server.on("upgrade", (req, socket) => { if (!own(req)) { socket.destroy(); return; } accept(req, socket); });
```

* **Check `Origin` on a WebSocket.** The same-origin policy does not cover it: without the check, a page on
  another site connected and received the messages.
* **Check `Host` on every request.** A site can point its own name at 127.0.0.1 after the page has loaded.
  The browser then sees one origin and lets the page read all. The `Host` header still has that name.
* **Compare whole values**, with the port, against a short list.
* **A GET from another site often has no `Origin`.** In Edge an `<img>` and a `no-cors` fetch both passed the
  function above. So change nothing on a GET, and refuse `Sec-Fetch-Site: cross-site` at an address that acts.
* **Never answer `Access-Control-Allow-Origin: *`** from a tool that reads files or runs commands.
* **Ask for a token as well where the server can act**: a random one made at start, in the address that
  the tool prints. A program that is not a browser can send any header.
* **Bind to 127.0.0.1**, and make `0.0.0.0` a thing that the user has to ask for.

Failure-mode check: **if a page on another site opens a socket to this port, what does it get?**

What a grant to another site means is `[R:a-cross-origin-grant-names-its-origins]`.

## Judge the path that the router will use, not the text that arrived [R:a-path-has-one-form-before-it-is-judged]

> Written down from Commits caddy 4ec5a5c3; astro bf9e6f9c1, 492e95f87, f38dec76a; vault e1c728322; consul d9206fc7e, 17874a546; keycloak 725d8aec32, 372cbab5c3; authelia 664d65d7f; vite 813ddd615; fasthttp 634ef44; authentik a751bc2b9; envoy 0aea250f89 -- read 2026-12-23.

One path has many spellings. If the check reads one and the router another, the difference is a way in.

```js
app.use((req, res, next) => (req.path.startsWith("/admin") ? requireAdmin(req, res, next) : next()));
app.get("/admin", handler);          // Express 5: GET /ADMIN is routed here, without the check

app.get("/admin", requireAdmin, handler);   // the check belongs to the route, and cannot miss it
```

Fastify 5 is exact about capitals and decodes the path: a check on `req.url` let `/%61dmin` pass.

* **Attach the check to the route**, or to the router that holds the protected ones. Then the matched
  route decides, and no text is compared.
* **Where one check must see all requests, ask the framework for the matched route**, such as
  `request.routeOptions.url` in Fastify, and refuse a request that matched none.
* **Bring the path to one form once, and pass that form on**: decode one time, resolve `.` and `..`, join
  double slashes. Decoding again further in gives `%252e` a second chance.
* **Refuse what has no good reason**: an encoded slash, a backslash, a zero byte, a path that still
  contains `..`. Where an id may hold a slash, as in `group%2Fproject`, split the path first and decode each
  part once.
* **A proxy and the service behind it are two readers.** A rule in the proxy for `/admin` protects only
  the spellings that the proxy knows, so the service checks again.
* **Decide what `;` means.** Some servers read `/admin;x` as `/admin` with a parameter. Envoy's router could
  ignore the parameter while its access check still saw it.
* **A file path is resolved and then compared** with the root that it must stay in, after links
  (`[R:a-file-tool-checks-the-path-after-its-links]`).
* **Test each rule with the other spellings**: `/ADMIN`, `/%61dmin`, `//admin`, `/x/../admin`, `/admin/`.

Failure-mode check: **do the check and the router read the same value, or two spellings of it?**

The same for a user name is in `[R:authorization-is-per-object-and-fails-closed]`.

## Delete a client's copy of every header your proxy sets, in every spelling [R:a-proxy-removes-the-headers-it-sets]

> Written down from Commits traefik 61b5bc4a, 51f6b043, b386964a, 108a5264; caddy 09630fa5, 947087ca; authentik e9347e88e; oauth2-proxy 14fd934; haproxy 8e581c25e -- read 2026-12-23.

The service behind the proxy trusts `X-Remote-User`. So it matters who else can write it.

```text
the client sends                      the service reads HTTP_X_REMOTE_USER
X-Remote-User: root                   ann          (the proxy set its own)
X_Remote_User: root                   ann, root    (another header until the names are changed)
Connection: X-Remote-User             nothing      (with Director: the proxy then deleted its own)
X-Remote-User: root, not signed in    root         (nothing to set, so nothing was removed)
```

* **Delete first, always, and then set.** Do it also for the request that has no user, and on the paths that
  skip sign-in.
* **Drop every header with an underscore in its name.** CGI, WSGI and PHP turn `-` and `_` into the same
  character. HAProxy and authentik drop them. Caddy found that a dot does it too.
* **Handle `Connection` before you set yours.** It names headers to remove, and it comes from the client. In
  Go use `Rewrite`, which does so. `Director` runs before the removal.
* **Compare names without regard to case**, also in a map that somebody filled directly.
* **Do it at the outer edge for every trusted name**, not only for those that this route uses.
* **Close the way round.** The service must be reachable only through the proxy.

Failure-mode check: **what does the service see if I send this header myself, in capitals, with underscores,
and signed out?**

The reading side is `[R:a-forwarded-address-is-a-claim]`.

## A request becomes a domain type before the handler runs, and unknown fields are refused [R:a-request-is-parsed-before-the-handler]

```rust
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceOrder { customer: CustomerId, lines: NonEmpty<OrderLine> }

async fn place_order(Json(order): Json<PlaceOrder>) -> Result<Json<Placed>, ApiError> {
    place(order).await
}
```

The handler's signature then states what it needs, and a request that does not fit never reaches it.
`CustomerId` checks itself while it is read (`#[serde(try_from = "String")]`), so there is no other way
to make one. This is `[R:parse-dont-validate]` at the edge of an HTTP service.

* **Refuse unknown fields in what you accept.** A client that sends `quantitiy` learns of it now.
  Ignore unknown fields in an answer that you receive, so that the other side can add some.
* **Parse the path, the query and the headers too**, into the same types: `Path<OrderId>`, not
  `Path<String>`.
* **Keep absent and null apart** where a partial update needs it: "not mentioned" leaves a value alone,
  and `null` clears it.
* **Turn the framework's refusals into your error format.** Axum answers 415, 400 or 422 with plain
  text of its own, unless the extractor is wrapped.
* **Never let a client's field reach a query as a column, a sort order or a file path.** Parse it into
  an enum of what is allowed.

Failure-mode check, for each handler: **which `if` in its body is about the shape of the request?**

## A request that changes something can be sent twice and still acts once [R:a-retried-request-acts-once]

A lost answer and a lost request look the same to the client. Whoever retries for safety then acts
twice, and whoever does not retry may not have acted at all. Only the server can settle it.

* **Let the client name the attempt**: an `Idempotency-Key` header, one random value per intention and
  the same on every retry. Require it for whatever costs money or leaves the system.
* **Store the key with the effect, in one transaction**, under a unique constraint. A key checked
  first and stored later lets two parallel retries through (`[R:a-read-then-write-is-one-transaction]`).
* **Answer the repeat with the first answer**, status included, and not with an error.
* **Same key, other body: refuse** with 422. It is a bug in the client. Keep a hash of the body to see
  it.
* **Scope the key to the user**, and state how long it is kept.
* **Prefer an operation that repeats naturally**: `PUT /orders/{id}` with an ID made by the client,
  "set to 5" and not "add 1". Then no key is needed.
* **Pass the key on.** If the handler calls a payment service, that call can be repeated too.
* **PUT and DELETE are promised to be idempotent**, and proxies and libraries may repeat them unasked.
  Deleting what is already gone is a success, or a 404 that changes nothing.

Failure-mode check, for each request that changes something: **the answer was lost and the client sent
it again: how many are there now?**

## A return address is parsed, compared by origin and sent back whole [R:a-return-address-is-parsed-before-it-is-followed]

> Written down from Commits gitea 9aaaf980f, 801843b01; oauth2-proxy ee5662e, 289a6cc; react-router c291048f; express 0867302d, 0b746953; authelia 42581dfe9; grafana be022d4239; casdoor 29897dda; mattermost 9d72bbfbd; metabase ebe2b8726f -- read 2026-12-23.

`/login?next=/orders` is safe only while the value stays on your site. A browser reads an address more
freely than your check does.

```js
const looksLocal = (s) => s.startsWith("/") && !s.startsWith("//");
looksLocal("/\\evil.example");      // true, and a browser goes to https://evil.example/
looksLocal("/\t/evil.example");     // true, and so does this one: tabs and newlines are removed

function safeReturn(base, given) {
  if (!URL.canParse(given, base)) return new URL("/", base).href;
  const to = new URL(given, base);
  const own = to.origin === base.origin && to.protocol === base.protocol;
  return own ? to.href : new URL("/", base).href;
}
```

* **Parse with the rules that the browser uses**, the WHATWG URL standard, against your own address.
  Compare the whole origin.
* **Send the parsed `href`, never the text you were given** and never only its path. The path of
  `/.//evil.example` is `//evil.example`, which is another site.
* **Do not repair the check with one more prefix.** oauth2-proxy, gitea and Express each came back to
  theirs for another spelling.
* **Compare the scheme as well.** The origin of `javascript:` is `null`, but the origin of
  `blob:https://own.example/1` is `https://own.example`, so the origin alone lets it through.
* **Take `base` from the configuration**, not from the `Host` header.
* **For a fixed set of places, accept a name and not an address**: `next=orders`.
* **Give the result a type** that only this function makes, and let `redirect` accept nothing else.

Failure-mode check: **if `next` is a slash, a backslash and another host, where does the browser go?**

The exact match that OAuth needs is `[R:an-oauth-client-uses-pkce-and-exact-redirects]`. The address in
`Host` is `[R:a-forwarded-address-is-a-claim]`.

## Before a server fetches an address from a user, check the address it connects to [R:a-server-checks-the-address-it-connects-to]

> Written down from Commits gitea f69e15afe, 97078b96c, 9e84deb96; mattermost 5d787969c; cal.com ad791f8ea; better-auth e64ff720f, 9247cb852; casdoor 128e73b6, 5734a7ed; directus 3c7f0e799 -- read 2026-12-23.

A webhook, a picture by address, a feed or an import makes your server a client. From where it stands it
can reach `localhost`, the private network and the cloud's metadata service.

A list of forbidden host names (`localhost`, `127.0.0.1`) let all of these reach the machine itself:

```text
http://localhost./            a dot at the end
http://[::ffff:127.0.0.1]/    IPv4 written as IPv6
http://[::]/                  the unspecified address
http://localtest.me/          a public name that resolves to 127.0.0.1
```

* **Check the IP address at the moment of connecting**, in the resolver hook of the HTTP client: the
  `lookup` option in Node, `Dialer.Control` in Go. A check before the request can get another answer from
  DNS than the request does.
* **Check a literal address as well.** Node does not call `lookup` for `http://127.0.0.1/`, so the hook alone
  lets it through.
* **Refuse by range, and in both families**: loopback, private, link-local, shared (100.64.0.0/10),
  multicast and unspecified. Use a library type for it, such as `net.BlockList`, which also reads
  `::ffff:127.0.0.1`. It does not read the IPv4 address in `64:ff9b::7f00:1` or `2002:7f00:1::`, so refuse
  `64:ff9b::/96` and `2002::/16` too.
* **Behind an HTTP proxy, check in the proxy.** The hook in your process sees only the proxy's own name.
* **Check every redirect**, or follow none. A check that runs at each connection does it by itself.
* **Where the partners are known, allow those and refuse the rest.** That list is short and stays true.
* **Give this client nothing of yours**: no cookies, no internal headers, a short limit for time and size.
* **Do not send the answer or the error back in full.** The difference between "refused" and "timed out"
  is a map of your network.
* **Put a firewall behind it.** A service that fetches for users needs no route to the metadata address.

Failure-mode check: **if this name resolves to 127.0.0.1, or redirects there, which line refuses it?**

Credentials on a redirect are `[R:a-credential-stays-with-its-origin]`. Limits are
`[R:every-request-has-a-limit]`.

## A server that is told to stop stops accepting, finishes what it has, and gives up after a limit [R:a-server-finishes-what-it-accepted]

```rust
let serve = axum::serve(listener, app).with_graceful_shutdown(stop.child_token().cancelled_owned());
tokio::select! {
    ended = serve.into_future() => ended?,
    () = async { stop.cancelled().await; tokio::time::sleep(GRACE).await } => {
        tracing::error!("requests were still open at the limit");
    }
}
```

* **`with_graceful_shutdown` waits without a limit.** Event streams, WebSockets and long polls do not
  end on their own. Give them the same stop signal, and put a limit around the whole.
* **Be reported unready first.** A load balancer goes on sending for a few seconds after the stop
  signal, so fail the readiness check, wait for it to notice, and then stop accepting.
* **Keep live and ready apart.** *Live* fails only when a restart would help. *Ready* says that it can
  serve now. A liveness check that asks the database restarts every instance when the database is
  slow.
* **Then finish the background work** that the requests left behind
  (`[R:shutdown-waits-for-what-was-started]`), and close the database last.
* **Start in the opposite order**: configuration, database and migrations first, and the port last. An
  open port means ready to whoever looks.

Failure-mode check: **during a deployment under load, what does a request see that arrived one
millisecond before the signal?**

## A shared cache keys on everything that shaped the answer, and never stores one that is personal [R:a-shared-cache-keys-on-all-that-shaped-the-answer]

> Written down from Commits undici cb75bbb3, 26c42c25, 270a8639; django 6e365f8d01, c0b7e5e4e4; netty f4081c5e9; deno 74ddcdd4e -- two of them with CVE numbers -- read 2026-12-23; extended from commits hono 568c2ec; directus 9b82d1284; next.js 7bb8889792, read 2026-12-23.

A cache answers the question "is this the same request?" with a key. Whatever changed the answer and is
not in the key makes two different requests look the same.

```http
Cache-Control: private, no-store      personal: a page for one signed-in user
Vary: Origin, Accept-Encoding         shared: these headers changed the answer
```

* **Mark a personal answer `private` or `no-store`** at the place that knows who is signed in. Make it the
  default for every route behind a login.
* **Do not count on the cache to see that a request was personal.** No cache keys on `Cookie` by itself.
  With `max-age=60` and no `private`, nginx 1.28 and undici 8 gave Alice's page to Bob. For a request with
  `Authorization`, nginx did the same. RFC 9111 3.5 forbids it unless the answer says `public`,
  `s-maxage` or `must-revalidate`, so those words on a personal answer share it.
* **Never store an answer that sets a cookie**, in a shared cache, whatever its other headers say.
  RFC 9111 7.3 lets a cache do it, so mark such an answer `private` or `no-store` yourself.
* **Name in `Vary` each request header that you read** to build the answer: `Origin`, `Accept-Language`,
  `Accept-Encoding`. Do it on every branch. Netty had left it out on one of three.
* **Do not build a stored answer from a header that is not in the key.** One request with a false
  `X-Forwarded-Host` then puts its link in everyone's page.
* **In a server process, undici's cache of type `private` is shared** by all the users you fetch for.
* **In a cache of your own, list the inputs and put each in the key**: method, host, path, query, user or
  tenant, language, version. A missing header and an empty one are two values.
* **Join the parts so that they cannot run together.** `"a" + "bc"` and `"ab" + "c"` are one key. Use a
  tuple or a separator that cannot occur.
* **Do not cache a failure as if it were the answer.** An outage of a second then lasts as long as the
  entry.
* **Test with two users**: ask as the first, ask as the second, and compare.

Failure-mode check: **which input could I change that changes the answer and not the key?**

What a cross-origin grant must say is `[R:a-cross-origin-grant-names-its-origins]`.

## A handler that needs a user takes one as an argument, and the check cannot be left out [R:a-signed-in-user-is-a-type]

```rust
async fn cancel(
    user: SignedIn,
    Path(id): Path<OrderId>,
    State(app): State<App>,
) -> Result<StatusCode, ApiError> {
    let order = app.orders.owned_by(&user, id).await?;   // needs the user, finds only their order
    order.cancel().await?;
    Ok(StatusCode::NO_CONTENT)
}
```

`SignedIn` has a private field, and only its `FromRequestParts` can make one, from a verified session
or token (`[R:a-token-is-verified-not-decoded]`). A handler that leaves it out has nothing to pass to
`owned_by`, so it does not compile.

* **In axum, `.layer` covers only the routes already added.** Put public and protected routes in two
  routers, add the layer to the finished protected one, and merge. `route_layer` does the same, and
  leaves an unknown path a 404 and not a 401.
* **Use the middleware as well as the type.** The layer refuses early, and the type proves that it was
  there.
* **Make a role a type too**: `Admin` in the signature, made only from a `SignedIn` who is one.
* **Being signed in is not being allowed.** Load by owner, not by ID with a check afterwards
  (`[R:authorization-is-per-object-and-fails-closed]`).
* **Test every route without credentials**, from a list of the routes, and name the public ones. A new
  route then fails the test until somebody has decided.

Failure-mode check, for each route: **if I delete the authentication middleware, does this still
compile and answer?**

## Limit the bytes that come out of the decompressor, not only those that go in [R:a-size-limit-counts-the-unpacked-bytes]

> Written down from Commits undici 7aac7f12; grpc-go 761e655b; tonic c1e6206; vector 3162ed1a2; urllib3 24d7b67; gitea 4f1f6d777; okhttp 84a028d8 -- read 2026-12-23.

Two hundred million zero bytes are 194,421 bytes of gzip. A limit on the request sees the second number.

```go
body := http.MaxBytesReader(w, r.Body, 1<<20)            // 98,040 bytes arrived: passes
z, _ := gzip.NewReader(body)
io.Copy(dst, z)                                          // 50,000,000 bytes, no error

n, err := io.Copy(dst, io.LimitReader(z, 1<<20+1))       // stops at 1,048,577
if n > 1<<20 { /* refuse */ }
```

* **Put a second limit after the decompressor**, and count while reading. A check on the finished buffer
  comes too late.
* **Read one byte more than the limit**, so that "too large" and "exactly full" are different.
* **Limit the number of encodings.** `Content-Encoding: gzip, gzip, gzip` multiplies each time. urllib3
  stops at five.
* **Do the same in a client.** Go's unpacks a gzip response by itself, and then the length it reports is
  unknown.
* **Look for the hidden ones**: a gRPC message, a WebSocket frame, a compressed token, a zip entry, a PNG.
* **For an archive, limit the total and the number of entries.** The sizes in its directory are claims.

Failure-mode check: **how many bytes can one request of the allowed size become?**

The other limits are `[R:every-request-has-a-limit]`.

## The status code tells the client whether to fix the request, to try again, or to give up [R:a-status-says-who-must-act]

Software reads the number. A retry library repeats a 503 and not a 400, a cache may keep a 200, and an
alert counts the 500s. The text in the body reaches none of them.

| Status | It tells the client |
|---|---|
| 400, 422 | the request is wrong: change it, and do not repeat it |
| 401 / 403 | say who you are / you may not |
| 404 | not here, also for what this user may not know of |
| 409, 412 | it conflicts with the current state: read again, then decide |
| 429, 503 | not now: come back after `Retry-After` |
| 500 | our fault, and someone should look |
| 502, 504 | a service behind us failed, or did not answer in time |

* **Decide it in one place**: one error enum for the API, and one exhaustive `match` from its variants
  to a status, with no `_` arm. A new failure then cannot compile until someone has chosen.
* **Give each error a stable code** in the body, such as `"code": "out_of_stock"`, for the cases that
  share a status. Clients must not compare messages.
* **A 500 means a bug or an outage.** If a client can cause one with a bad request, it is a missing
  4xx, and it hides the real ones.
* **201 with `Location`** for something made, **202** for something only accepted, **204** for nothing
  to say.
* **Send `Retry-After` with 429 and 503**, or each client invents a delay.

Failure-mode check, for each error a handler can return: **reading only the number, would a client do
the right thing next?**

## What the API sends is a type of its own, and a published field never changes its meaning [R:an-answer-is-not-the-database-row]

```rust
#[derive(serde::Serialize)]
struct OrderView { id: OrderIdView, state: OrderStateView, total: MoneyView }

impl From<&Order> for OrderView {
    fn from(order: &Order) -> Self {
        Self { id: order.id().into(), state: order.state().into(), total: order.total().into() }
    }
}
```

With `Serialize` on the row itself, whoever adds `password_hash` or `internal_note` to the table has
published it, and no line of the API changed.

* **Derive `Serialize` only on types made to be sent.** A row or a domain type without it cannot be
  returned at all, so the mistake does not compile.
* **Within a version, only add**: optional request fields, and new response fields. Removing,
  renaming, requiring, or changing a unit or a meaning is a new version or a new field.
* **A new value of an enum can break clients too.** Document from the beginning that values may be
  added, and have your own clients keep an `Unknown` case.
* **Send an amount as an integer or a string, with its currency** (`[R:money-is-not-a-float]`), and an
  ID that can exceed 2^53 as a string (`[R:a-number-is-not-an-integer]`).
* **Send times in RFC 3339, with their offset**, and put the unit in the name of a duration:
  `timeout_ms`.
* **Pin the shape with a test** that compares the JSON with a stored copy, so that a change of
  contract shows in the diff.

Failure-mode check, for each response type: **if someone adds a field to the table today, does a
client see it tomorrow?**

## An error answer carries a code and a reference, and the cause goes to the log [R:an-error-answer-hides-the-cause]

```json
{ "type": "https://api.example.com/errors/out-of-stock", "title": "Out of stock",
  "status": 409, "code": "out_of_stock", "reference": "01JF8Q3W" }
```

* **Write the cause to the log and give the client the reference** that finds it. Support then asks for
  eight characters and not for a screenshot.
* **Use one format for every error**, the framework's own included. RFC 9457 defines a common one,
  `application/problem+json`.
* **Make the safe way the only way.** The error type that becomes a response has a variant such as
  `Internal { reference }` with no field for a message, so there is no place for a database error's
  text to go.
* **Tell the client everything about its own mistake**: which field, and what was expected. Hiding
  that protects nobody. All wrong fields at once are better than one at a time.
* **Answer the same for "no such user" and "wrong password"**, and in about the same time
  (`[R:an-answer-does-not-say-who-has-an-account]`).
* **Catch a panic at the edge**, with `tower_http`'s `CatchPanicLayer`, so that the client gets a 500
  and not a closed connection. Then count it as a bug.

Failure-mode check, for each error response: **which words in it came from a library?**

## Serve an uploaded file so that a browser cannot run it on your origin [R:an-uploaded-file-is-not-a-page-of-yours]

> Written down from Commits discourse 772f611f49; casdoor 4e2f98c0; cal.com 821bd37b3; authentik 418998199; gitea 682632157 -- read 2026-12-23.

An SVG image is a document, and it may contain a script. Opened by its address, it runs with the origin that
served it.

```text
Content-Type: image/svg+xml                                         the script ran
  ... and X-Content-Type-Options: nosniff                           the script ran
  ... and Content-Security-Policy: default-src 'none'; sandbox      it did not
no Content-Type, and HTML in the body                               the script ran
  ... and X-Content-Type-Options: nosniff                           it did not
```

* **Send all three with each upload**: a `Content-Security-Policy` with `sandbox`, `X-Content-Type-Options:
  nosniff`, and a `Content-Type` from your own list. Each stops something that the others do not. The policy
  on a file did not stop a page from loading it with `<script src>`: only a type that is not a script's,
  together with `nosniff`, did.
* **Send `Content-Disposition: attachment`** for whatever need not be shown.
* **Serve uploads from another domain** where you can, one that has no cookies.
* **Change an image to PNG or JPEG** where the picture is all you want. An SVG cleaner has to be right about
  everything.
* **Decide the type from the content, on the server.** The name and the type in the upload are the client's
  words.
* **Set the headers at the place that serves the files.** Middleware in the application does not see what
  the proxy or the storage service sends.

Failure-mode check: **if I upload an SVG with a script and open its address, whose cookie does it have?**

## Every request is limited in size, time and number before any work is done for it [R:every-request-has-a-limit]

```rust
let app = routes
    .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
    .layer(TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, REQUEST_LIMIT));
```

* **Size.** Axum's 2 MiB default holds for extractors such as `Json` and `Bytes`. A handler that takes
  the raw `Request` or streams the body has none, and `tower_http`'s `RequestBodyLimitLayer` covers
  both. Set it near what the route needs.
* **Inner sizes as well.** A small body can ask for much: a list of 100,000 IDs, a page size of a
  million, a deeply nested document. Put the maximum in the type. A compressed body needs a second limit,
  after it is unpacked (`[R:a-size-limit-counts-the-unpacked-bytes]`).
* **Time.** Axum sets none. A `TimeoutLayer` drops the handler, so read
  `[R:a-handler-stops-when-its-client-leaves]` first.
* **Number.** Limit requests in progress, and refuse beyond that with 503. A fast refusal keeps the
  service alive, and a growing queue does not.
* **Per client.** Limit the expensive and the guessable -- login, search, export -- by account and by
  address, with 429 and `Retry-After`.
* **Header and idle time** are the reverse proxy's part, if there is one. Know whether it sets them.

Failure-mode check, for each route: **what is the most that one request may cost, and which line says
so?**

## Every credential that cannot be federated expires, has a named owner, and can be revoked without an outage [R:a-credential-expires-and-has-an-owner]

> Written down from NIST SP 800-57 Part 1, Recommendation for Key Management (cryptoperiods); OWASP Secrets Management Cheat Sheet; extended from commits vaultwarden f1ff613; casdoor dc906f06; kratos e6af6db3; supabase auth cf74a14; cal.com 613e9f078, read 2026-12-23.

Federation (`R:a-workload-holds-no-stored-key`) removes most stored secrets. What remains is a
liability with three required attributes, and a credential missing any one of them is unmanaged.

* **An expiry, set at issue.** Choose the shortest lifetime the rotation procedure can sustain.
  An organisation policy that caps lifetimes beats a calendar reminder.
* **An owner** -- a team or a person who answers for it -- recorded beside the secret in the
  secret manager's metadata, not in a wiki.
* **A rehearsed rotation.** Two valid credentials overlap during rollover: issue the new one,
  deploy it, verify, revoke the old. Rotation is then routine, and revoking during an incident is
  not the first time anyone has tried it.

Keep it in a secret manager the workload reads at run time -- never in a repository, an image
layer, or a CI variable a debug step can print -- and scan for it anyway: a leaked-credential gate
on push, with push protection where the host offers it.

Tokens issued to people follow the same shape: access tokens short (minutes), refresh tokens
rotated on use and revocable server-side, and sessions ended on logout and on any password or
authenticator change.

* **End everything that the old password had opened**: other sessions, refresh tokens, "remember this
  device" for the second factor, and reset links that are still in a mailbox. The same holds when the email
  address changes. Vaultwarden, Casdoor, Kratos, Supabase Auth and Cal.com had each left one alive.
* **A new reset link ends the older ones.**

Failure-mode check: **if this credential leaked an hour ago, who would be paged, and how long until
it stops working?**

## Disabling an account or changing its password ends every session and token it has [R:a-disabled-account-loses-its-sessions-and-tokens]

> Written down from Commits argo-cd 20ed703e0; authentik 7329df298, 5ebcd8342; zitadel 1494f91f8; grafana a3a7916597; gitea 688d4a1f7, c43eb7c33; vaultwarden 448e6ac, f1ff613; mastodon 844870273, 5fb1c3e93; better-auth 67743ed6e; immich 382481735 -- read 2026-12-23.

Sign-in checks the account. Every later request checks the session, and the session was made before the
change.

```sql
SELECT a.id FROM session s JOIN account a ON a.id = s.account_id
WHERE s.token = ?1 AND NOT a.disabled AND s.created_at >= a.valid_from;
```

With three sessions, one of a disabled account and one from before a password change, the plain lookup by
token found all three. This one found the third only.

* **Check the account at each use, not only at sign-in.** With the query above one update ends everything. A
  list of sessions to delete misses the one created meanwhile.
* **Set `valid_from` to now** when the password, the second factor or the e-mail address changes, and when
  the user asks to sign out everywhere.
* **Mind the clock's step.** With times in whole seconds, a session made in the same second as the change
  passed the query. A counter on the account, copied into each session and compared with `=`, has no such gap.
* **Test the session's own end too.** The query above leaves it out.
* **Count every credential the account can hold**: sessions, refresh tokens, OAuth grants, API keys, SSH
  keys, "remember this device" tokens. Two projects ended the sessions and forgot one of the others.
* **A token that is checked without the database lives until it expires.** Keep it to minutes, and check the
  account when it is refreshed.
* **Put it in the one function that changes the account.** One project did it in a single API method, and
  the other ways to delete the user did not.
* **A sign-in must not enable the account again.** One project's sign-in undid an administrator's decision.
* **After a password change, keep the current session only by giving it a new identifier.**

Failure-mode check: **an hour after I disable this account, which of its credentials still works?**

When to disable is `[R:a-grant-ends-when-its-reason-ends]`. The new identifier is
`[R:a-sign-in-starts-a-new-session]`.

## A federated trust names exactly which workload may assume it, by issuer, audience and subject [R:a-federated-trust-pins-the-subject]

> Written down from GitHub Docs, Security hardening with OpenID Connect (the sub claim, its customisation, and the repository_id and repository_owner_id claims); AWS IAM User Guide, creating a role for OIDC federation; Google Cloud, Workload Identity Federation with deployment pipelines (attribute conditions).

Federation replaces "who holds the key" with "who satisfies the condition". A token from a shared
issuer -- GitHub's `token.actions.githubusercontent.com`, GitLab's, a public cluster's -- is genuine
for every tenant of that issuer, so the condition is the only thing that tells your job from
anyone else's.

```json
"Condition": {
  "StringEquals": {
    "token.actions.githubusercontent.com:aud": "sts.amazonaws.com",
    "token.actions.githubusercontent.com:sub": "repo:acme/payments:environment:production"
  }
}
```

* **Issuer, audience and subject -- all three.** The audience stops a token minted for another
  service being replayed here; the subject says which workload. A condition on `aud` alone admits
  the whole provider.
* **Pin the subject exactly.** `repo:acme/*` admits every repository in the organisation, and
  `repo:acme/payments:*` admits every branch and every `pull_request` run. Prefer a protected
  **environment** in the subject, so the role is reachable only after that environment's required
  reviewers and branch rules have passed.
* **Pin immutable identifiers where the provider offers them.** A repository or organisation
  *name* can be freed and registered again by someone else; GitHub's `repository_id` and
  `repository_owner_id` claims cannot. Put them in a customised `sub` template, or add them as
  conditions.
* **On Google Cloud, set an attribute condition on the provider** -- map `assertion.repository_id`
  and restrict on it -- and bind the role to that attribute's principal set, never to the whole
  pool.
* **One role per deploy target**, so a pinned subject buys a small blast radius
  (`R:a-grant-is-derived-from-use`).

The trust anchor must sit where the workload cannot write it
(`R:anchor-outside-the-checked-partys-reach`): a job that can edit its own role's trust policy has
granted itself whatever that role can reach.

Failure-mode check: **which other repository, branch or pull request on this issuer could mint a
token that satisfies this condition?**

## Code from a fork runs without your secrets and without a token that can write [R:a-forks-code-never-runs-with-your-secrets]

> Written down from Commits dgraph 4543aab; boa c9aaad1; cue 61bcbc9; materialize deb8d58a; langchain 1a95252f0; grafana cd5c383c0a; prisma e58b9dacd; checkout f9e715a -- read 2026-12-23.

On GitHub, `pull_request` from a fork gets no secrets and a token that only reads. `pull_request_target` and
`workflow_run` get both, because they are meant to run your code and not theirs.

```yaml
on: pull_request_target
steps:
  - uses: actions/checkout@<commit>
    with: { ref: "${{ github.event.pull_request.head.sha }}" }   # their code
  - run: npm ci && npm test                                      # with your token
```

* **Use `pull_request` for everything that builds, tests or lints.** One project had chosen the other for
  its lint job.
* **Split a job that needs both.** The first half runs on `pull_request` and only stores the number of the
  request. The second, on `workflow_run`, has the token and never touches the fork's files.
* **Treat what the first half stored as input.** A request can change the first half itself, and a number
  that is a number may name another request. Find the request from the run's own commit, and read its labels
  and state from the API.
* **Give a machine of your own to no fork**, under either trigger. What one run leaves there, the next finds.
* **Building is running.** An install script, a test, a build file or a linter's configuration is code.
* **A job on `pull_request_target` that checks nothing out is fine**: one that sets a label needs the right
  to write and no files. Give it that permission only.
* **Forbid the trigger with a check** that has a short list of exceptions. Prisma has such a check.

Failure-mode check: **which workflow of mine runs a file that a stranger can change, and what is in its
environment?**

The token's size is `[R:a-grant-is-derived-from-use]`. A title spliced into `run:` is
`[R:never-build-a-command-from-text]`.

## Every grant is tied to the reason it exists, and is removed automatically when that reason ends [R:a-grant-ends-when-its-reason-ends]

> Written down from NIST SP 800-53 Rev. 5, AC-2 Account Management (including disabling inactive accounts); RFC 7643 and RFC 7644, System for Cross-domain Identity Management (SCIM).

Access that has no recorded reason has no condition for removal, so it is never removed.

* **Grant through groups that mirror the reason** -- team, role, project -- driven from the HR
  system or identity source of truth, so a move or a departure changes group membership and access
  follows. A direct individual grant is an exception, with an expiry.
* **Provision with SCIM** to every application that supports it, so disabling a person in the
  identity provider disables them everywhere. List the applications that cannot, and deprovision
  those by a checked procedure on the day.
* **Temporary grants carry their expiry from creation**
  (`R:standing-privilege-is-elevation-that-expires`).
* **Disable on inactivity**: a person's account unused for a set period, a service identity with no
  authentication in its last-used data, a key never used. Disable first; delete after a grace
  period.
* **Access reviews show usage.** Present last-used dates and the grant's reason, and default unused
  grants to removal.
* **The leaver checklist covers what the identity provider cannot see**: personal access tokens and
  SSH keys on code hosts, service keys they issued, shared secrets they knew
  (`R:a-credential-expires-and-has-an-owner`).

Failure-mode check: **if this person changed teams today, which of their grants would still be there
in a month, and why?**

## A permission set is derived from what the principal actually does, never granted by wildcard or by a broad built-in role [R:a-grant-is-derived-from-use]

> Written down from AWS IAM User Guide, Security best practices in IAM, and IAM Access Analyzer policy generation; Google Cloud, IAM role recommendations and the guidance against basic roles; Microsoft Azure RBAC best practices.

Least privilege is a measured set, not an aspiration. A grant is the list of actions, on the list
of resources, that this principal has a reason to touch -- written down, scoped, and reviewable.

* **No wildcards in production policy.** `"Action": "*"`, `"Resource": "*"`, `s3:*` on every
  bucket: each is a decision not made. Where an API genuinely needs a resource wildcard (some list
  calls), scope the action and add conditions.
* **No basic roles.** Google Cloud's Owner, Editor and Viewer, and broad built-ins such as
  `AdministratorAccess` or subscription-wide `Contributor`, carry thousands of permissions. Use a
  predefined service role or a custom one.
* **Derive from use.** Run the workload under a candidate policy outside production, then generate
  or trim the policy from what it actually called: IAM Access Analyzer's policy generation from
  CloudTrail, Google Cloud's role recommender, last-accessed data. Repeat on a schedule; unused
  permissions are found, not remembered.
* **Scope by resource and condition**: a named bucket, a resource tag, a source network,
  `aws:PrincipalOrgID`. A permission with no resource scope covers everything of that type,
  including what is created next year.
* **Put guardrails above the grant.** Service control policies, organisation policies and
  permission boundaries cap what any grant inside them can reach, so one over-broad grant is not a
  full escape.
* **Lint policies in the gate** (`R:an-iam-change-is-reviewed-as-code`): a wildcard fails before it
  ships.

Failure-mode check: **if this principal's credentials were stolen now, what could the thief do that
its job never does?**

## Spend a one-time code in the same step that accepts it [R:a-one-time-code-is-spent-in-one-step]

> Written down from Commits keycloak 11c147887a (CVE-2026-118030), 641c549949; dex da93fee; gitea f3bdcc58a, a5a323ccc; authelia 5d3e7a018 -- read 2026-12-23; extended from commits supabase auth bdbf01e; node-oidc-provider 9fec9d67, 5f95881a; better-auth 54c1b693c, read 2026-12-23.

A one-time password, an authorization code, a device code, a reset link and an invitation are all good for
one use. The proof of that use is a write, and only one request may win it.

```sql
-- wrong: SELECT the code, check it, then mark it used. Two requests pass the check.
DELETE FROM codes WHERE code_hash = ? AND expires_at > ? RETURNING user_id;
-- no row: refuse. It was used, it is too old, or it never existed.
```

* **Let one conditional write decide**: a `DELETE ... RETURNING`, an `UPDATE ... WHERE used_at IS NULL`,
  or a compare-and-swap of the counter. Count the rows, and refuse on zero.
* **Choose `UPDATE` where a second use must be recognised.** After a `DELETE` a used code and an invented
  one look the same. Keep the row until it expires, and the second use can end what the first one gave.
* **Issue the session after that write**, never before it or beside it.
* **Record the last accepted step of a time-based code.** It stays valid for its whole window, usually 30
  seconds and often more, so without a record it can be used again. Keep a record of used proofs as long as
  the proof is accepted, clock allowance included. node-oidc-provider and better-auth kept it too short.
* **Bring the code to one form before both checks.** In gitea a space around a used code made it look new.
* **Treat a second use as a signal.** For a refresh token, end the whole family (RFC 9700 4.14.2). A grace
  period for a client that asked twice is not in that RFC, and a thief can use it too, so keep it to seconds.
* **Limit the wrong tries.** Six digits are a million values: count the failures for each account (RFC 4226
  7.3), and store such a code under a keyed hash, since a plain one is searched at once.
* **Spend a mailed link on a POST.** Programs that scan mail open links. Show a page with a button.
* **Store a hash of the code**, with an expiry that is checked in the same statement.
* **Test it with many requests at once.** Exactly one may succeed. In SQLite, eight threads with one code:
  read-then-write accepted it more than once in 200 rounds of 200, and each single statement above never.

Failure-mode check: **if this request arrived twice in the same millisecond, which line refuses the
second?**

The database half is `[R:a-write-checks-how-many-rows-it-changed]`. Codes in OAuth also need
`[R:an-oauth-client-uses-pkce-and-exact-redirects]`.

## A passkey counts as multi-factor only when the server requires and checks the user-verified flag [R:a-passkey-is-two-factors-only-with-uv]

> Written down from W3C Web Authentication Level 3 (user presence and user verification, the authenticator data flags, UserVerificationRequirement); NIST SP 800-63B-4 (multi-factor cryptographic authenticators).

WebAuthn reports two different facts. **User presence** (`UP`, flag bit 0) means someone touched
the authenticator. **User verification** (`UV`, bit 2) means the authenticator itself checked a PIN
or a biometric. A passkey with `UV` is something you have *and* something you know or are; without
it, it is only something you have.

* **Passwordless sign-in requests `userVerification: "required"` and then checks that `UV` is set
  in the response.** The request option is advice to the client; `"preferred"`, the default, lets
  an authenticator with no PIN sign anyway. Only the flag inside the signed `authenticatorData` is
  evidence.
* **As a second factor after a password, `UP` alone is acceptable** -- the password is the other
  factor. Record which case applied, so an audit can tell a two-factor sign-in from a one-factor
  one.
* **Record the assurance on the session**: which credential, whether `UV` was verified, and when.
  A step-up for a sensitive action -- changing the recovery address, adding an authenticator, a
  large transfer -- re-runs the ceremony with `UV` required instead of trusting the sign-in's.
* **Do not infer it from the authenticator type.** A platform authenticator usually verifies; a
  security key with no PIN or fingerprint enrolled cannot. Check the flag, every time.

Failure-mode check: **if someone picked this authenticator up off a desk, what would they still
need in order to sign in?**

## Every principal is exactly one human or one workload; nothing is shared, and neither borrows the other's credentials [R:a-principal-is-one-human-or-one-workload]

> Written down from NIST SP 800-53 Rev. 5, AC-2 Account Management, IA-2 Identification and Authentication (Organizational Users) and IA-9 Service Identification and Authentication; CIS Controls v8, Control 5 Account Management.

The audit log, the deprovisioning process and the blast radius all assume that a principal is one
thing. A shared identity breaks all three together.

* **People sign in as themselves**, through the identity provider, with their own MFA. A shared
  `admin` login, a team mailbox used as an account, a cloud root user used day to day: replace each
  with individual accounts and a group that grants the role.
* **Workloads run as workloads.** A pipeline using an engineer's token stops working the day they
  leave -- or, worse, keeps working. Give it its own federated identity
  (`R:a-workload-holds-no-stored-key`).
* **People do not become service accounts.** Where a person must act with a workload's
  permissions, use audited impersonation or role assumption that keeps their own identity in the
  session (AWS `sts:SourceIdentity`, Google Cloud service-account impersonation, logged with the
  caller) instead of downloading the service account's key.
* **One workload, one identity.** Two services sharing a role share each other's permissions and
  each other's compromise; the union of two jobs is neither job's least privilege
  (`R:a-grant-is-derived-from-use`).
* **The cloud root and global-admin accounts are break-glass only**
  (`R:standing-privilege-is-elevation-that-expires`).

Failure-mode check: **for the last privileged action in this log, can I name the one person or the
one deployment that took it?**

## Compare a secret with a function that takes the same time for every wrong answer [R:a-secret-is-compared-in-constant-time]

> Written down from Commits casdoor 5b3bc2b9; better-auth ed7b6c9ac; authelia c310049fa; authentik b32f33b6f, 28a07c7eb; oauth2-proxy ad57a93; mattermost 414fadb35; grafana 053868f593; jose 96b2d47; keycloak ecb3abbf3f; hono 91def7ca; node-oidc-provider 7d964caa -- read 2026-12-23.

`==` stops at the first character that differs. A caller who can ask many times can learn from the time.

```js
import { createHmac, randomBytes, timingSafeEqual } from "node:crypto";
const KEY = randomBytes(32);
const mac = (s) => createHmac("sha256", KEY).update(s).digest();
const same = (given, expected) => timingSafeEqual(mac(given), mac(expected));
```

* **Use the library's function**: `timingSafeEqual` in Node, `hmac.compare_digest` in Python,
  `subtle.ConstantTimeCompare` in Go, `MessageDigest.isEqual` in Java, the `subtle` crate in Rust.
* **In Python, pass bytes.** `hmac.compare_digest` raises `TypeError` for a `str` that is not ASCII, so a
  strange token becomes a 500.
* **Hash both sides first.** Node's function throws when the lengths differ, and an error for a wrong
  length is an answer of its own. Go's returns at once.
* **Do not pad to an equal length by hand.** With a buffer sized by `string.length`, "éa" was equal to "éb".
  Count bytes, or let the hash do it.
* **Better, never compare.** Store the hash of a token and look it up by that hash. For a MAC or a password,
  call the library's `verify`.
* **Give an unknown user the same work.** If a missing account skips the password hash, the time says who is
  registered. Hash against a fixed dummy.
* **Give a secret a type without equality.** In Rust, a `Secret` with no `PartialEq` makes `a == b` a compile
  error (E0369), and one method `matches` does the right thing.

Failure-mode check: **for each `==` with a secret on one side: who may call it, and how often?**

Storing only the hash is also in `[R:a-one-time-code-is-spent-in-one-step]`.

## A sign-in starts a new session, with a new identifier [R:a-sign-in-starts-a-new-session]

> Written down from Commits passport 7e9b9cf, a77271f; gitea bcc13f388; grafana 1e5778174c; authelia 3816aa4df, bf517e6bd -- read 2026-12-23.

The identifier in the cookie is the key to the session. If it was there before the sign-in, someone else
may know it: from a shared computer, a sister site that can set cookies, or a link.

```js
app.post("/login", async (req, res, next) => {
  const user = await verify(req.body);
  if (!user) return res.sendStatus(401);
  req.session.regenerate((err) => {            // a new identifier; the old one is dead
    if (err) return next(err);
    req.session.userId = user.id;
    res.redirect(303, "/");
  });
});
```

Without `regenerate`, the cookie planted before the sign-in answered as the user. With it, as nobody.

* **Make a new identifier at every rise in rights**: the password, the second factor, the switch to an
  administrator. Authelia did it for the first factor and later for the second.
* **Delete the old session in the store.** A new cookie alone leaves the old key working.
* **Carry over by name what must survive**, such as a basket. Copying the whole object copies what an
  attacker put there.
* **Accept only identifiers that you made.** An unknown one gets a new session, not one under that name.
* **End the session at sign-out in the store too**, not only in the browser.
* **Name the cookie with `__Host-`**, and set `Secure`, `Path=/`, `HttpOnly` and `SameSite`. No sister site can
  then set it. With a `Domain`, or another path, the browser refuses the cookie.
* **Test it**: take a cookie, sign in with it, and use the old value again. It must be nobody.

Failure-mode check: **if I knew this browser's cookie an hour before the sign-in, what can I do now?**

What else ends a session is `[R:a-credential-expires-and-has-an-owner]`.

## A bearer token is verified -- signature under a pinned algorithm, issuer, audience and time -- before any claim in it is read [R:a-token-is-verified-not-decoded]

> Written down from RFC 7519, JSON Web Token; RFC 8725, JSON Web Token Best Current Practices; RFC 7517, JSON Web Key; extended from commits keycloak 068526593d, read 2026-12-23.

Base64 is not a signature. Every claim in a token is attacker-controlled text until the signature has
been checked against a key you chose, and the token's context against what you expected.

* **Call a maintained library's verifying entry point, never its `decode`**, and configure all of
  what follows.
* **Take the algorithm from your configuration, never from the header.** Allow-list exactly the
  algorithms the issuer uses (`RS256`, `ES256`, `EdDSA`). `alg: none` and the
  RSA-public-key-as-HMAC-secret confusion both work only where the header chooses.
* **Take the key from the issuer you configured**: its discovery document's `jwks_uri`, selected by
  `kid`, cached and refreshed on rotation. Never take it from a `jku`, `x5u` or embedded `jwk` header in
  the token being checked.
* **Require `iss` to equal the expected issuer exactly, and `aud` to contain this service.** A token
  minted for another API of the same issuer is genuine, and must still be refused here.
* **Check `exp` and `nbf`**, with a small explicit clock-skew allowance: seconds, not hours.
* **Use the bytes you verified.** If the signature is checked over the raw text and the message is then
  read by another parser, a repeated or encoded name can give the second one a message nobody signed
  (keycloak 068526593d). Read the claims from the verifier's own result, and refuse duplicates.
* **Check the token type** where the issuer sets `typ` (RFC 8725's explicit typing), so an ID token is
  never accepted as an access token.
* **Parse the verified claims into a domain type once.** A handler receives a `VerifiedPrincipal`,
  never a raw token, so "forgot to verify on this route" is not expressible.
* **Keep access-token lifetimes short, and put revocation where it can work.** A JWT cannot be revoked
  before it expires.

Failure-mode check: **if I hand this endpoint a token I signed myself, carrying the claims I want,
which line refuses it?**

The key's source is a case of `[R:anchor-outside-the-checked-partys-reach]`; the domain type, of
`[R:parse-dont-validate]`; the lifetime, of `[R:a-credential-expires-and-has-an-owner]`.

## A WebAuthn ceremony is verified on the server against a challenge it issued, the expected origin and RP ID, the flags it requires, and the credential it stored [R:a-webauthn-ceremony-is-verified-server-side]

> Written down from W3C Web Authentication Level 3, Registering a New Credential and Verifying an Authentication Assertion (the relying-party operations); FIDO Alliance, Client to Authenticator Protocol (CTAP) 2.

FIDO2's guarantee is a signature that the server verifies. Everything the browser does is input
to that verification, and a relying party that skips a step has WebAuthn's user experience without
its security. Use a maintained server library that implements the specification's relying-party
steps -- `webauthn-rs`, Yubico's `java-webauthn-server`, `py_webauthn`, `@simplewebauthn/server`,
`go-webauthn` -- and configure it. Do not parse CBOR or COSE keys by hand.

What the server checks, and the library must be configured to check:

* **The challenge**: at least 16 bytes from a CSPRNG, generated server-side, bound to this session
  and this ceremony, used once, expiring in minutes. A challenge the client chose proves nothing; a
  reused one is a replay.
* **`clientDataJSON`**: `type` is `webauthn.create` or `webauthn.get` as appropriate, `challenge`
  equals the one issued, and `origin` is in an explicit allow-list of your origins -- exact match,
  never a suffix.
* **`rpIdHash`** in `authenticatorData` equals the SHA-256 of your RP ID.
* **Flags**: `UP` is set, and `UV` is set whenever policy requires user verification
  (`R:a-passkey-is-two-factors-only-with-uv`).
* **The signature**, over `authenticatorData || SHA-256(clientDataJSON)`, with the public key stored
  at registration for *this* credential ID -- and that credential belongs to the account being
  signed into. On a usernameless (discoverable-credential) sign-in, the account is the one the
  `userHandle` and the stored credential name, never a username the client also sent.
* **`signCount`**: if the stored and received counts are both non-zero and the received one is not
  greater, flag a possibly cloned authenticator. Synced passkeys commonly report 0 every time; that
  is not an error.
* **At registration**: store the credential ID, public key, sign count, transports, AAGUID and the
  `BE`/`BS` flags, and refuse a credential ID already registered to another account. Verify
  attestation only where a policy uses it (`R:phishing-resistant-means-origin-bound`); `none` is
  the right default for a consumer site.

Model the ceremony's states as types (`R:typestate-for-protocols`): an issued challenge that
verification consumes can be neither reused nor skipped.

Failure-mode check: **if an attacker replays yesterday's assertion, or one signed for another
origin, which check refuses it?**

## A workload authenticates by the identity its platform attests, never by a key copied into it [R:a-workload-holds-no-stored-key]

> Written down from Google Cloud, Workload Identity Federation and Best practices for managing service account keys; AWS IAM User Guide, OIDC federation and EKS Pod Identity; Microsoft Entra Workload ID, workload identity federation; the SPIFFE specification.

A workload's identity is something its platform can prove, not something you hand it. Every
mainstream runtime issues the workload a signed, short-lived statement of who it is, and the cloud
exchanges that statement for a short-lived credential. Use that path, and keep no key to steal.

| Runs on | Attested identity | Exchanged at |
|---|---|---|
| GitHub Actions, GitLab CI, other CI | the job's OIDC ID token (`permissions: id-token: write`) | AWS `AssumeRoleWithWebIdentity`, Google Cloud Workload Identity Federation, an Entra federated credential |
| Kubernetes | a projected service-account token | EKS Pod Identity or IRSA, Workload Identity Federation for GKE, AKS Workload Identity |
| A cloud VM or function | the instance metadata service | the attached role or service account -- nothing to store |
| On-premises or across clouds | an X.509 or JWT SVID from SPIFFE/SPIRE, or a machine certificate | the cloud's federation endpoint, or AWS IAM Roles Anywhere |

* **Let the SDK's default credential chain find it.** Code that reads a key from an environment
  variable and passes it to the client by hand is code that will be given a key.
* **Forbid key creation where the platform allows it**: the Google Cloud organisation policy
  `iam.disableServiceAccountKeyCreation`, a service control policy denying `iam:CreateAccessKey`
  outside a named exception. The exception list is the inventory of what still holds a secret.
* **What genuinely cannot federate** -- a third-party API that issues only static keys -- is
  governed by `R:a-credential-expires-and-has-an-owner`, not waved through by this rule.
* **The trust condition is now the secret.** Federation moves the attack from stealing a key to
  satisfying a trust policy; `R:a-federated-trust-pins-the-subject` is the other half of this rule,
  and neither is safe without the other.

When a leaked key is found, report where it is and how long it is, never the key
(`R:report-the-hit-not-the-match`), and revoke it before anything else: rewriting the commit does
not un-leak it.

Failure-mode check: **if this workload's whole configuration were published tomorrow, what in it
would still authenticate?**

## Answer the same, in the same time, whether or not the account exists [R:an-answer-does-not-say-who-has-an-account]

> Written down from Commits keycloak 72baa368c1, a46b9453ec; authelia e95c6a294, 9a8c6602d; better-auth caf9ceeea; vaultwarden 88bea44; gitea 2cb5ec598; discourse 5b9da3ab3b -- read 2026-12-23.

The words "wrong user name or password" are the same for both. The time is not: a password hash is slow on
purpose, and it is skipped when there is nobody to check.

```js
const account = users.get(name);
if (!account) return false;                        // 0.02 ms, and 105 ms for a real account

const a = users.get(name) ?? nobody;               // nobody: a fixed salt and a random hash
const ok = timingSafeEqual(hash(password, a.salt), a.hash);
return ok && users.has(name);                      // 113 ms, and 111 ms for a real account
```

* **Do the slow work in both cases**, with the same cost settings. When the settings are raised, the
  stand-in must follow. An account whose hash still has the old cost is told apart until its next sign-in:
  29 ms against 117.
* **Count failed attempts for a name that does not exist as well**, or the lock-out tells.
* **Find the other early returns**: an empty password, a disabled account, an account that signs in
  elsewhere.
* **Answer a reset the same for everybody**: "if there is an account, we have sent a mail". Send the mail
  after the answer, from a queue.
* **Cover sign-up, invitations and the second-factor page.** Sign-up can say it in a mail to the address.
* **Order the checks**: whether the caller may ask at all comes first, or 403 and 404 tell the two apart.
* **Limit attempts by address and by account.** This hides a difference, and only a limit stops the patient.

Failure-mode check: **can I tell the two cases apart with a stopwatch?**

The error text is `[R:an-error-answer-hides-the-cause]`. The comparison is
`[R:a-secret-is-compared-in-constant-time]`.

## Know a user by issuer and subject, never by an email address [R:an-email-address-is-not-an-identity]

> Written down from Commits casdoor 7c6e5206, 1a406376, d929e6a2; cal.com 9ae238175; zitadel 2ad5cf14, dbbab754; supabase auth deb6d9e; vaultwarden 8835ccb; kratos 8e29b68a; grafana b1fc0861f1; better-auth da7e50bee; OpenID Connect Core 5.7 and 8.1 -- read 2026-12-23.

An email address is a way to reach someone. It changes, it is given to another person later, and some
providers report one that nobody has checked.

```sql
CREATE TABLE identities (
  issuer  TEXT NOT NULL,
  subject TEXT NOT NULL,
  user_id INTEGER NOT NULL REFERENCES users(id),
  PRIMARY KEY (issuer, subject)
);
```

* **Find the user by `iss` and `sub` together.** One provider's `sub` means nothing at another.
  A provider may also make a different `sub` for each site, from the host of its redirect address (OpenID
  Connect Core 8.1). Ask before you move to another domain.
* **Do not link by a matching address.** Let the user sign in the old way first, with the second factor if
  the account has one, and add the new identity from there.
* **If you must link by address, ask two things**: is `email_verified` true, and may this provider speak
  for this domain? A company's own provider may, for its own domain only.
* **Refuse when the answer is missing.** An absent `email_verified` is not a yes.
* **Compare the `sub` of the userinfo answer with the `sub` of the ID token**, and drop the answer if they
  differ. Vaultwarden's library could do it, and was not told what to expect.
* **Search inside one tenant.** Zitadel linked across organisations.
* **When an address changes, it is unverified again**, and the reset links sent to the old one stop working.
* **An address that is taken but unverified** proves nothing about who took it. Whoever registers it first
  must not keep their password when the owner arrives.

Failure-mode check: **if I register my victim's address at a provider that never checks it, whose account
do I open?**

One account for each person is `[R:a-principal-is-one-human-or-one-workload]`. The token itself is
`[R:a-token-is-verified-not-decoded]`.

## An IAM change -- a role, a policy, a trust, a grant -- is made in version-controlled code, reviewed for what it grants, linted, and reconciled against what is live [R:an-iam-change-is-reviewed-as-code]

> Written down from AWS IAM Access Analyzer, policy validation and custom policy checks; Google Cloud, Policy Intelligence and organisation policy constraints; the Open Policy Agent and Cedar policy languages.

IAM configuration is the most security-sensitive code in the estate, and the code most often
changed by hand.

* **Declare it** -- Terraform or OpenTofu, CloudFormation, Pulumi, Crossplane -- and apply it only
  from a pipeline whose own identity is federated and narrowly trusted
  (`R:a-federated-trust-pins-the-subject`). People read; the pipeline writes.
* **Review it for what it grants, not for what it says** (`R:review-against-contract-not-plan`).
  The reviewer needs the effective-permissions change, not only the text diff: a role described as
  read-only whose policy includes `iam:PassRole` can write.
* **Lint it in the gate**: wildcard actions and resources, `iam:PassRole` or `sts:AssumeRole` on
  `*`, a public `"Principal": "*"`, a federated trust with no subject condition, known escalation
  paths. IAM Access Analyzer's policy checks, Checkov, Trivy and Conftest policies all run against
  a plan before it applies.
* **Reconcile live against declared.** Run drift detection on a schedule, and alert on IAM changes
  made outside the pipeline -- the audit-log events for `PutRolePolicy`, `AttachRolePolicy`,
  `UpdateAssumeRolePolicy`, `SetIamPolicy`. A change that bypassed review is an incident until
  explained.
* **The pipeline that applies IAM cannot widen its own trust**
  (`R:anchor-outside-the-checked-partys-reach`): its role is managed from a separate, more
  restricted stack.

Failure-mode check: **for the last permission granted in this account, can I find the pull request,
the reviewer and the reason?**

## Refuse an empty password before an LDAP bind [R:an-ldap-bind-needs-a-password]

> Written down from Commits dex 6e3e174; vault 0699b2150; gitea f0a989c1d -- read 2026-12-23; RFC 4513 5.1.2.

A bind with a name and no password is a legal request for an anonymous connection. Some servers grant it,
and the answer is "success".

```text
ldapwhoami -x -D uid=ann,dc=x -w wrong    ldap_bind: Invalid credentials (49)
ldapwhoami -x -D uid=ann,dc=x -w ""       anonymous      exit 0
```

The second line is the right user name, no password, and a success.

* **Refuse the empty password in the program, before the bind.** Then the server's settings do not matter.
* **Do not rely on the server.** OpenLDAP refuses this by default, and allowed it above with `allow
  bind_anon_dn`. You do not control the directory that a customer connects.
* **Check the text that will be sent**, after any trimming.
* **Refuse a failed search as well.** No entry, or more than one, is not a user.
* **Test it**: sign in as a real user with an empty password.

Failure-mode check: **which line refuses the empty password, and does it run before the bind?**

The search before the bind is `[R:text-in-an-ldap-filter-is-escaped]`.

## An OAuth client uses the authorization code flow with PKCE, exact redirect-URI matching and state and nonce, never the implicit or password grants [R:an-oauth-client-uses-pkce-and-exact-redirects]

> Written down from RFC 9700, Best Current Practice for OAuth 2.0 Security; RFC 7636, Proof Key for Code Exchange; OpenID Connect Core 1.0; RFC 9449, OAuth 2.0 Demonstrating Proof of Possession (DPoP).

The OAuth 2.0 Security Best Current Practice (RFC 9700) retired the shortcuts most tutorials still
show.

* **Authorization code with PKCE, for every client**, public and confidential alike:
  `code_challenge_method=S256` and a fresh high-entropy `code_verifier` per request. PKCE stops a
  stolen or injected authorization code being redeemed by anyone but the client that started the
  flow.
* **No implicit grant** (`response_type=token`): it puts access tokens in the URL fragment, the
  browser history and referrer headers. **No resource-owner password grant**: a client that
  collects passwords defeats the identity provider's MFA, FIDO2 included
  (`R:phishing-resistant-means-origin-bound`).
* **Exact redirect-URI matching.** Register full URIs and compare by exact string. A wildcard
  subdomain or a prefix match lets an open redirect, or any page on the domain, receive the code.
* **`state` binds the response to the session that started it, and OpenID Connect's `nonce` binds
  the ID token to it.** Generate both per request and verify both on return.
* **The ID token is for the client; the access token is for the API.** The client verifies the ID
  token (`R:a-token-is-verified-not-decoded`) to learn who signed in. It never sends an ID token to
  an API as authorization, and an API never accepts one.
* **Keep tokens out of page script's reach where possible** -- a backend-for-frontend holding them
  server-side behind an HttpOnly session cookie -- and rotate refresh tokens on use or
  sender-constrain them (DPoP, mutual TLS).
* **Use a certified OpenID Connect library** rather than assembling URLs and parsing responses by
  hand.

Failure-mode check: **if an attacker obtained the authorization code from a log or a redirect, what
stops them redeeming it?**

## Authorization is decided per request, per object, in one place, and anything it cannot answer is a deny [R:authorization-is-per-object-and-fails-closed]

> Written down from OWASP API Security Top 10 (2023), API1 Broken Object Level Authorization and API5 Broken Function Level Authorization; OWASP Authorization Cheat Sheet; extended from commits keycloak f2326fc9f4, 6619484c65, f115df863f; authentik 5a185bbb5; gitea a5a323ccc; authelia b8985b57b, b6d1d60ba, read 2026-12-23; extended from commits supabase auth b6878c2; next-auth d008b9b7, read 2026-12-23.

Knowing who the caller is answers nothing about what they may do. Every request that reaches a
resource asks a second question -- may *this* principal perform *this* action on *this* object --
and the default answer is no.

* **Per object, not per route.** `GET /invoices/{id}` behind a sign-in is a read of every invoice
  by every user until the handler checks that invoice's owner or tenant against the caller. Load the
  object and authorize against its attributes, or filter the query by the caller's tenant so other
  rows are never fetched.
* **One decision point.** Route every check through one authorization function or policy engine
  (OPA, Cedar, a library such as Casbin), invoked by the framework's middleware, so "this route
  forgot" is a missing annotation a test can find rather than a missing `if` nobody can.
* **Every door runs the same check.** A second way in (a device flow, an API token, basic auth, a
  package registry) must refuse a disabled account, an expired token and a missing PKCE as the first one
  does. Keycloak, authentik and gitea had each left one open.
* **Bring a name to one form before you compare it**, in the login, the ban list and the access rule.
  Authelia missed a ban when the user name was written in other letters.
* **Fail closed.** No matching rule, an engine error, a timeout, an unknown role, an unparseable
  claim: each one is a deny. Model the outcome as `Allow | Deny(reason)`, matched exhaustively --
  never a boolean that an exception path leaves `true`
  (`R:make-illegal-states-unrepresentable`).
* **A token outlives a ban.** Look at the account's state as well as the signature, on each request or at
  least at each refresh. Supabase Auth had answered banned users for as long as their token lived.
* **An error object is not a user.** NextAuth returned one where a session was expected, and a check for
  "something is there" let it pass.
* **The caller's identity comes from the verified token** (`R:a-token-is-verified-not-decoded`),
  never from a request field. A `user_id` or `tenant_id` in the body is an input to check, not a
  principal.
* **Test the negative.** For each endpoint, a test that a user in another tenant gets a refusal. A
  suite of happy paths cannot see this class at all.

Failure-mode check: **if I change the ID in this request to one I do not own, which line says no?**

## Phishing-resistant MFA is FIDO2/WebAuthn or PKI bound to the origin; a code the user can type or a prompt they can approve is not [R:phishing-resistant-means-origin-bound]

> Written down from NIST SP 800-63B-4, Digital Identity Guidelines: Authentication and Authenticator Management (phishing resistance, AAL2 and AAL3, syncable authenticators); CISA, Implementing Phishing-Resistant MFA (fact sheet, 2022); OMB M-22-09; W3C Web Authentication Level 3.

A factor resists phishing when the secret it proves cannot be presented to the wrong site, even by
a user who has been fooled. FIDO2/WebAuthn does this mechanically: the browser puts the page's
origin into what the authenticator signs, and each credential is scoped to one relying-party ID,
so a credential for `bank.example` never signs for `bank-example.login.top`. The user's judgement
is not part of the check.

| Factor | Phishing-resistant |
|---|---|
| FIDO2 security key; platform passkey (Windows Hello, Touch ID, Android) | yes -- origin-bound by the browser |
| Smart card, PIV or certificate-based authentication bound to the TLS channel | yes |
| Push approval, with or without number matching | no -- the user approves the attacker's session |
| TOTP app, SMS, voice call, emailed code or link | no -- relayable in real time |

* **Privileged accounts use FIDO2 and nothing else.** Administrators, identity-provider admins,
  cloud-console and CI/CD owners, break-glass accounts: enforce it with the identity provider's
  authentication-strength or conditional-access policy, not by asking.
* **Offer a phishing-resistant option to everyone.** NIST SP 800-63B-4 requires an AAL2 verifier
  to offer one.
* **Synced or device-bound is a decision, recorded.** A synced passkey's private key lives in a
  platform account and can be restored onto a new device. NIST allows syncable authenticators at
  AAL2 and requires a non-exportable key at AAL3. Where AAL3 is the target, require device-bound
  credentials -- by attestation, or by refusing a credential whose backup-eligible (`BE`) flag is
  set -- and accept that a lost key is then a recovery event
  (`R:recovery-is-the-weakest-authenticator`).
* **Remove the weaker factor; do not add FIDO2 beside it.** A sign-in page that still accepts SMS
  is phished through the SMS path. An account is as strong as its weakest enrolled method.

Failure-mode check: **if the user typed their password into a perfect copy of this sign-in page,
what would the attacker still be missing?**

## Account recovery is an authenticator, and an account is only as strong as its weakest enrolled method or recovery path [R:recovery-is-the-weakest-authenticator]

> Written down from NIST SP 800-63B-4 (multiple authenticators and account recovery); CISA, Implementing Phishing-Resistant MFA (fact sheet, 2022).

An account's strength is the minimum over every way in. A phishing-resistant sign-in with an SMS
reset is an SMS-protected account with extra steps.

* **Enrol at least two authenticators before a strong factor is enforced** -- two security keys,
  or a key and a platform passkey -- so a loss is an inconvenience, not a recovery event. Ask for
  the second at enrolment, when the user is already there.
* **Recovery binds to something of equal strength**: another enrolled FIDO2 credential, recovery
  codes generated at enrolment and stored hashed, or identity re-proofing in person or against a
  verified credential. Not an email link, not SMS, not knowledge questions.
* **A help-desk reset is a ceremony, not a conversation.** It requires verification a caller cannot
  obtain by research -- a live check against an identity document, an approval from the person's
  manager through a separately authenticated channel -- and it notifies the account on every
  channel it has.
* **Every recovery and authenticator change is an event**: notify the user out of band, log it, and
  treat a recovery followed at once by a new authenticator enrolment as high risk.
* **Remove what was replaced.** Enrolling FIDO2 and leaving TOTP enabled keeps the TOTP path open
  (`R:phishing-resistant-means-origin-bound`).

Failure-mode check: **if I wanted this account and could not phish its key, which path would I try
next?**

## Administrative access is elevated just in time, for a stated reason, and expires; standing admin is reserved for monitored break-glass accounts [R:standing-privilege-is-elevation-that-expires]

> Written down from NIST SP 800-207, Zero Trust Architecture; NIST SP 800-53 Rev. 5, AC-6 Least Privilege; Microsoft Entra, Privileged Identity Management and emergency access account guidance.

Privilege that is always on is always available to whoever holds the session. Make it something
you ask for.

* **Eligible, not active.** Engineers are *eligible* for an admin role and activate it for a bounded
  time -- an hour, a shift -- with a reason, a ticket reference, and phishing-resistant
  re-authentication at activation (`R:phishing-resistant-means-origin-bound`). Roles that can
  change production add an approver. Entra Privileged Identity Management, Google Cloud's
  Privileged Access Manager, a temporary-elevation workflow over AWS IAM Identity Center, or a vault
  issuing short-lived credentials all provide this.
* **Expiry is automatic.** Removal does not depend on anyone remembering; the grant ends at its
  deadline.
* **Elevation is an event.** Alert on activation, and log who, why, and what was done during it.
* **Break-glass accounts**: two of them, not dependent on the federated identity provider that may
  be what is down, protected by FIDO2 keys held in separate places, excluded from conditional-access
  rules that could lock them out, alerting on every sign-in, and exercised on a schedule. An
  emergency account nobody has signed into since it was created is a hypothesis, not a control.

Failure-mode check: **if an administrator's laptop were compromised right now, what could the
attacker do without triggering an approval or an alert?**

## Escape a value for the place in LDAP where it goes: a filter, a name, or neither [R:text-in-an-ldap-filter-is-escaped]

> Written down from Commits gitea 6efbe4943; keycloak c8009b4627; authentik a1076d784; dex 3705207, for the password; metabase 51bb58265c and vault eadbe9650, for a name -- read 2026-12-23; RFC 4514 2.4; RFC 4515 3.

A filter is a small language. The user name is data inside it, as in SQL, but there are no parameters.

```text
(uid=*)               finds ann and bob
(uid=\2a)             finds nobody: it means a user whose name is an asterisk
(cn=Ann (Ops))        Bad search filter (-7)
(cn=Ann \28Ops\29)    finds ann
```

* **In a filter, use the library's filter escape**: `ldap.EscapeFilter` in Go, `escape_filter_chars` in
  python-ldap. It writes `*`, `(`, `)`, `\` and the zero byte as `\2a`, `\28`, `\29`, `\5c` and `\00`.
* **In a distinguished name, use the other one.** There the special characters are `,`, `+`, `"`, `\`, `<`,
  `>` and `;`, the zero byte, a space or `#` at the beginning, and a space at the end. One project used these
  in a filter, and `*` passed.
* **Escape the password for neither.** It is a field of the bind request. Escaping it locked out the users
  with a special character in theirs.
* **Escape values that come from the directory too.** A group's name can contain brackets.
* **Then require exactly one entry**, and bind as that entry's own name.

Failure-mode check: **what does this search find for a user named `*`?**

The rule for SQL is `[R:a-value-is-bound-never-spliced]`.

## Treat a read or a write of zero bytes as an end, because the next call gives zero again [R:a-count-of-zero-ends-the-loop]

> Written down from Commits rustls 27bce5de; futures-rs 92c78c2; redb 6d131f9; cloud-hypervisor b3a5a7a -- read 2026-12-23.

```rust
while off < data.len() {
    match w.write(&data[off..])? {
        0 => return Err(io::ErrorKind::WriteZero.into()),    // without this line it never ends
        n => off += n,
    }
}
```

With a writer that always takes 0 bytes, the loop without the line was still at 0 after a million calls (Rust
1.96). `write_all` returned `WriteZero` after one.

* **Use the function that knows this**: `write_all`, `read_exact`, `read_to_end`, `io::copy`. In Go use
  `io.ReadFull` and `io.Copy`. Write the loop only where they do not fit.
* **In Go, a `Read` that gives `0, nil` is not the end.** Only `io.EOF` is. A loop that stopped at zero got `ab`
  from a reader that `io.ReadAll` read as `abcd`.
* **On a datagram socket, zero is an empty packet.** The next read gave the next packet.
* **In your own loop, handle three cases**: an error, zero, and a count.
* **Name the end by what you expected.** In the middle of a record it is `UnexpectedEof`. At its start it is
  the normal end.
* **Retry on `Interrupted`, and wait for readiness on `WouldBlock`.** Zero is neither of them.
* **An empty buffer also gives zero.** `read(&mut [])` returned `Ok(0)` with data still there. Do not call it
  with one, and do not take that zero for the end.
* **A loop must have progress in each turn.** Compare the offset before and after, and stop when it is the same.
* **Test with a writer that returns 0, and with a file that is shorter than its header says.**

Failure-mode check, for each loop that adds a count: **which line runs when the count is zero, again and
again?**

A block that is empty at the end is `[R:the-last-block-can-be-full]`.

## Sort what comes out of a hash map before anyone sees the order [R:a-hash-map-has-no-order]

> Partly held by type:house_types::KeyMap + lint:clippy::disallowed_types[std::collections::HashMap] where the controls pack is installed; whether a hash map in another language, or inside a dependency, is walked to make an output is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits terraform 48aa56a3; helm 6991a0a5; tools fe90550fe; client-go d54b530c; vault 1bf1ea212; temporal 0223ca6fd; gvisor 439868ff1; swc 62f7f655a9; meilisearch 9eaf048a0; nomad 709f20c04 -- read 2026-12-23.

Go and Rust change the order on purpose. A test with one entry never shows it.

```go
for name := range handlers { fmt.Fprintln(out, name) }                               // a new order each time
for _, name := range slices.Sorted(maps.Keys(handlers)) { fmt.Fprintln(out, name) }  // one order
```

A map of four keys gave four orders in 100 walks on Go 1.27.5. In Rust 1.96, 100 `HashMap`s with the same
five keys gave 69.

* **Sort where the order gets out**: a file, a list for a person, a hash, a signature, a cache key, a message.
* **In Rust, use `BTreeMap` for such data**, or `IndexMap` to keep the order of insertion. The type then says
  that the order counts, and nobody can forget to sort.
* **Never take "the first match" from a map.** If two entries fit, name the rule that decides, and give equals
  a second key.
* **Two machines that must reach the same state may not walk a map.** The clock is out for the same
  reason: a semgrep rule in nomad forbids `time.Now()` in its replicated state.
* **A sum of floats depends on the order too.** So does which error is reported first.
* **Test with ten entries, and run it 20 times**: `go test -count=20`.

Failure-mode check, for each loop over a map: **if the order were reversed, what would a person or another
program see?**

Rows from a database have the same property: `[R:rows-have-no-order-unless-asked]`. Which order to choose is
`[R:order-by-explicit-rank]`.

## Build a key from several parts so that each part's end can be seen [R:a-key-marks-where-each-part-ends]

> Written down from Commits traefik b5ace8eb; opentelemetry-collector 24210a76; pingora 51fb7e7; jaeger 74c1123 -- read 2026-12-23.

```text
"ab" + "c"   = "abc"
"a"  + "bc"  = "abc"          two different pairs, one key

"2:ab" + "c" and "1:a" + "bc"       the length comes first: always different
```

* **Use a structure as the key where the language allows it.** `struct { a, b string }` in Go and a tuple in
  Rust compare part by part.
* **Where it must be text or bytes, write each length before its value.** Write the number of values too, if
  it can change.
* **A separator works only if no part can contain it.** With `|`, the parts `a|b`, `c` and `a`, `b|c` are one
  key. The collector used a zero byte, and header values can bring one.
* **Do the same for a hash.** Two calls of `write` are one stream of bytes. Rust's `Hash` for `str` adds an
  end mark, and a raw `write(s.as_bytes())` does not.
* **Hashing a joined text does not help.** Equal texts have equal hashes.
* **Take the case seriously where a user picks a part**: a name, a header, a path. That person can choose the
  collision.
* **Say "absent" in another way than "empty".**
* **Test that `("ab", "c")` and `("a", "bc")` give two keys**, and with the separator inside a part.

Failure-mode check: **can I get the parts back from the key alone?** If not, two sets of parts can
share it.

Which values belong in the key at all is `[R:a-shared-cache-keys-on-all-that-shaped-the-answer]`.

## Expect a mapped file to shrink, and a write to it to find the disk full [R:a-mapped-file-can-shrink]

> Written down from Commits qdrant 41654cfb1; prometheus 5d82387c0; questdb 80722bfa9; go 8ab37b1baf; folly 5a8dade25, diffs read; prometheus 40eac6677, sqlite 0fbb50ee1 and influxdb 0fcab0207, messages or titles read -- read 2026-12-23.

A mapping has the length that you asked for. The file has the length that it has now. An access to a page past
the end of the file is a signal and not an error, and it ends the process.

```text
map 16 KB, then the file is cut to 5000 bytes      read page 2: SIGBUS
the same with MAP_PRIVATE                          read page 2: SIGBUS
byte 6000, past the end but in its last page       reads 0, with no error at all
64 MB file from ftruncate, on a 16 MB disk         write: SIGBUS after 16 MB
the same with posix_fallocate                      "No space left on device", before any write
map an empty file                                  mmap: Invalid argument
```

* **Reserve the space before you write through a mapping**: `posix_fallocate`, not `ftruncate`. Compare its
  result with 0. It returns the error number and leaves `errno` alone: on a full disk it gave 28, so `< 0` is
  never true.
  `ftruncate` makes a file with holes, and the disk is asked for blocks only when you write.
* **Map only files that nobody shortens.** Your writer makes a new file and renames it into place. Then the old
  mapping keeps the old file.
* **Ask the open file for its length, not the path.** qdrant took the length of a new file with the same name
  and grew the mapping of the old one.
* **Test every offset from the file against the mapped length**, count times size included. folly tested that
  one header fits, and then read them all.
* **Take an empty file as a case of its own.**
* **In Rust, state who can change the file in the `SAFETY` comment.** `Mmap::map` is `unsafe` for this reason,
  and the borrow checker cannot see another process.
* **Use `read` for a file that others own.** It returns a short count, and that you can handle.

Failure-mode check: **who else can shorten this file while it is mapped, and what happens to this process
then?**

Pages that are not there yet, though the file is, are `[R:allocated-is-not-resident]`.

## Test whether one path lies under another part by part, because /tenant1 is also the start of /tenant1234 [R:a-path-prefix-ends-at-a-separator]

> Written down from Commits seaweedfs 05ed5c9a, 29981f8d; rclone f75008de0; fiber edb585be; mimir 226d3818; deno c026afebd -- read 2026-12-23.

```go
strings.HasPrefix("/tenant1234/x", "/tenant1")          // true

func under(p, dir string) bool {                        // both cleaned before
	rest, ok := strings.CutPrefix(p, strings.TrimSuffix(dir, "/"))
	return ok && (rest == "" || rest[0] == '/')
}
```

`under` gave true for `/tenant1` and `/tenant1/a`, and false for `/tenant1234/x`. It also gave the same with
`/tenant1/` as the folder, and true for everything under `/` (Go 1.27).

* **Write the test once, as a function with a name**, and use it for each permission, route and listing.
  seaweedfs repaired one place, and later the next.
* **In Rust, compare `Path` values.** `Path::starts_with` goes part by part and was false here.
  `str::starts_with` was true. They look the same in a call, so check the type.
* **Clean both sides first.** `/tenant1/../b` passes both tests, in Go and in Rust.
  `[R:a-path-has-one-form-before-it-is-judged]` says how.
* **Decide what an empty prefix means.** Here it lets everything in, and it is what an unset setting gives.
  For a permission, refuse it.
* **To open files in one folder, use `os.Root`** (Go 1.24) instead of a test on the text. It also stops links
  that lead out.
* **The same holds for every name with parts**: a host (`evil-example.com` ends with `example.com`), a key in
  a bucket, a topic, a test name.
* **Test with a sibling**: `a` and `ab`, one allowed and one not.

Failure-mode check: **is `/data-old` inside `/data` for this code?**

A redirect target is `[R:a-return-address-is-parsed-before-it-is-followed]`.

## Limit how deep input may nest before you follow it [R:nested-input-has-a-depth-limit]

> Partly held by pack-detector:parser-without-a-depth where the controls pack is installed; whether functions that call each other, or a walk over the parsed value, have a limit is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits ripgrep 48242a7; helix 475345df; deno 6a9963a96; just bfceb8f; qdrant e99c1f009; meilisearch 1ad880002; nushell 00469de93; polars a51beee6d; wezterm 29d01fc8; go-redis 2366014; vault eedc2b742; go 6a6d115f9a -- read 2026-12-23.

A stack that is used up is not an error you can catch in Go or Rust. The process ends, with every other
request in it.

```rust
fn value(input: &mut Input, depth: u32) -> Result<Value, Error> {
    let depth = depth.checked_sub(1).ok_or(Error::TooDeep { limit: MAX_DEPTH })?;
    match input.peek()? { b'[' => list(input, depth), _ => scalar(input) }
}
```

A small reader without the limit, given 5,000,000 `[` in a debug build on Rust 1.96, printed
`has overflowed its stack` and ended. `serde_json` answered `recursion limit exceeded` at column 128. Go's
`encoding/json` refused 20,000 levels with `exceeded max depth`.

* **Pass the remaining depth as an argument**, and return an error at zero. The limit goes in one named
  constant.
* **Choose the limit from the stack you run on.** A debug build and a worker thread have less room.
  meilisearch had a limit and had to lower it when its parser grew.
* **Data that points to other data can point back.** Keep the set of visited nodes.
* **Look at everything that walks the tree**: the printer, the comparison, the copy. In Rust a long chain of
  `Box`es can use up the stack in its own `Drop`.
* **Say "too deep" in the error.** polars reported a syntax error for a query that was only deep.
* **Test at the limit, one past it, and at 100,000**, on the smallest stack you support.

Failure-mode check, for each function that calls itself: **who decides how often, and what stops them?**

A length from outside is `[R:an-announced-length-is-a-claim]`.

## Test with an input that fills the last block exactly [R:the-last-block-can-be-full]

> Written down from Commits rclone 8f47b6746; rustup 929a14f7; atuin 46022a3 -- read 2026-12-23.

Most lengths leave a rest. One length in every block size does not, and a test with a random length seldom
hits it.

| 4 bytes a block | 7 bytes | 8 bytes | 0 bytes |
|---|---|---|---|
| ends on the first short block | 4, 3 | 4, 4, **0** | **0** |
| skips an empty block | 4, 3 | 4, 4 | none |

Run on Go 1.27 with `io.ReadFull`.

* **Handle the data and the end as two questions**: first "did I get anything", then "is this the end".
* **Decide what an empty input gives**: no blocks, or one that is empty. Some services need one, and some
  refuse it.
* **Say what a number means in its name.** atuin mixed "the last record that the other side has" with "the
  first one that it does not have". `first_missing` leaves no place for a plus one.
* **Write a range as start included, end not included.** Then the length is `end - start`, and the next range
  begins at `end`.
* **Count blocks with `len.div_ceil(size)`**, not with `len / size + 1`.
* **Test with 0, 1, size - 1, size, size + 1 and twice the size**, with a small block size, and compare the
  joined blocks with the input.

Failure-mode check: **what does this do when the input is exactly one block long?**

Pages from a service that names the next page are `[R:a-list-comes-in-pages]`.

## Text for a machine is made with Locale.ROOT [R:a-case-change-names-its-locale]

> Written down from Commits kafka c9e355086b, 9d71489ff0; netty b9eaceaf6, e6d7cf793; pgjdbc c4b21e4c; jetty.project 145e4bee71, cbe543c77e; quarkus 45840fb8c9; junit5 347e3119d; neo4j f96ac2f0144; tomcat 5d651e4949; jedis 81caef76; grpc-java 0e45e0404; micrometer 0e6575627 -- read 2026-12-23.

The short forms use the locale of the computer they run on. Your test computer hides it.

```java
Method.valueOf("info".toUpperCase());              // tr-TR: no enum constant, the I has a dot
Method.valueOf("info".toUpperCase(Locale.ROOT));   // INFO everywhere

String.format("i=%d", 4096);                       // ar-EG: i= and four Arabic digits
"i=" + 4096;                                       // i=4096 everywhere
```

* **Give `toLowerCase` and `toUpperCase` a locale each time.** `Locale.ROOT` for keywords, headers, enum
  names, file extensions and map keys. The user's own locale for text that a person reads.
* **Compare with `equalsIgnoreCase`** where you only compare. It does not use a locale.
  It does accept two letters from outside ASCII, the dotless i and the Kelvin sign, for `i` and `k`.
* **`String.format` and `formatted` change numbers too.** `%d` takes the digits of the locale and `%.1f` its
  decimal sign: `1,5` in German. `%s` and `%x` do not.
* **`DecimalFormat` takes `DecimalFormatSymbols.getInstance(Locale.ROOT)`** when a program reads the result.
* **Let the build find it**: Error Prone `StringCaseLocaleUsage` for the case change and `DefaultLocale` for
  the formats. Neither is on by default at error level.
* **Run the tests once with `-Duser.language=tr -Duser.country=TR`**, and once with `ar` and `EG`.

Failure-mode check: **who reads this text next, a person or a program?**

The same mistake with character sets is `[R:open-names-its-encoding]`.

## The function you give computeIfAbsent does not touch the map [R:a-map-function-leaves-the-map-alone]

> Written down from Commits spring-framework f5d36aa47a; trino 8a6390c245; pulsar 344905f136; junit5 f29de38d1; elasticsearch b154c843065 -- read 2026-12-23.

`ConcurrentHashMap` runs your function while it holds the lock on that part of the table.

```java
Long fib(int n) { return n < 2 ? n : memo.computeIfAbsent(n, k -> fib(k - 1) + fib(k - 2)); }
// ConcurrentHashMap: IllegalStateException: Recursive update.  HashMap: ConcurrentModificationException

Long fib(int n) {
    if (n < 2) return (long) n;
    Long known = memo.get(n);
    if (known != null) return known;
    long v = fib(n - 1) + fib(n - 2);      // worked out first, outside the map
    memo.putIfAbsent(n, v);
    return v;
}
```

* **Work the value out first, then call `putIfAbsent`**, where doing the work twice does no harm.
  Where the value is an object that others share, use what `putIfAbsent` returns: if it is not null, another
  thread won, and yours is not in the map.
* **Where the work may run only once, store a future.** Put a new `CompletableFuture` with `putIfAbsent`; the
  thread that won completes it, outside the map. The same key asked for again inside its own load still
  waits for itself.
* **It fails only for some keys.** Two keys clash when they share a bin, so a test with other names passes.
* **Two threads can stop each other.** One computes key 1 and asks for 2, the other computes 2 and asks for
  1. Both stood still, with no exception.
* **A slow function blocks other keys.** A `put` of a different key waited the full 500 ms of a load.
* **A callback on a future that is already complete runs at once**, inside your function. A cleanup that
  removes the key then fails unseen, and the failed future stays in the map. Pulsar moved its cleanup to
  `exceptionallyAsync`.
* **Keep to the value.** `map.merge(k, 1, Integer::sum)` and `computeIfAbsent(k, x -> new ArrayList<>())` are
  what these methods are for.

Failure-mode check: **does this function, or anything it calls, reach the same map or wait for a thread?**

The general rule is `[R:only-your-own-code-runs-under-a-lock]`.

## A permit, a lock or a pool slot is given back once, on every path out [R:a-permit-is-given-back-once-on-every-path]

> Written down from Commits spring-framework 14579b7848; resilience4j 2f3d998c; redisson c1b02f29e; netty 430fdff6b, 21dd89eb6, da4c183d9; pulsar 5be997af1b; pgjdbc b5080e76; tomcat babbe9deb1, eb0a043e66; trino 414730194e; kafka 446b071a2e, 2cf3c3ad9b; elasticsearch e4bc1f8e93e; vert.x 802eb446c; jetty.project 5b0427f9cc; logging-log4j2 6c9418ff4; caffeine 21e94dd1 -- read 2026-12-23.

A leaked permit makes no noise. The service loses one slot for each failure, and stops at the last one.

```java
sem.acquire();
pool.execute(() -> { try { work(); } finally { sem.release(); } });   // refused: 0 of 1 left, for ever

sem.acquire();                       // outside the try: if it throws, there is nothing to give back
try {
    work();
} finally {
    sem.release();
}
```

* **Put the acquire directly before the `try`**, with nothing between them. Inside the `try`, an interrupted
  `acquire()` still runs the `finally`, and a semaphore of one then holds two. With a lock the `unlock()`
  throws `IllegalMonitorStateException`, and the caller never sees the interrupt.
* **Until the task has started, the permit is yours.** `execute` can refuse, and `Thread.start` can throw
  `OutOfMemoryError`. Catch `Throwable` there, give the permit back, and throw it on.
* **Give it back once.** If the executor runs the task in the caller, the task and your `catch` both release.
  Put the permit in an object whose `close()` works once.
* **Release in `whenComplete` or `doFinally`**, not in `thenApply` or `doAfterTerminate`. A failure skips the
  first, a cancel the second. Attach it to the source: if somebody cancels the future that `whenComplete`
  returned, the release never runs.
* **Code you were given can throw**: a predicate, a listener, a ticker. Resilience4j and Caffeine each lost
  a slot there.
* **Decide once whether you took it.** Tomcat asked the configuration at `lock()` and again at `unlock()`,
  and somebody changed it in between.
* **Test it**: refuse the task, throw from the callback, cancel the wait, and assert `availablePermits()`.

```java
public final class Permit implements AutoCloseable {
    private final Semaphore from;
    private final AtomicBoolean open = new AtomicBoolean(true);
    private Permit(Semaphore from) { this.from = from; }
    @MustBeClosed public static Permit take(Semaphore s) throws InterruptedException {
        s.acquire();
        return new Permit(s);
    }
    @Override public void close() { if (open.compareAndSet(true, false)) from.release(); }
}
```

With `try (Permit p = Permit.take(sem))` the compiler writes the release, and Error Prone's `MustBeClosed`
refuses a `take` outside a `try`.

Failure-mode check: **if the next line throws, or never runs, who gives this back?**

For streams and connections see `[R:close-what-you-open]`; for the interrupted wait,
`[R:an-interrupt-is-passed-on]`. The Go cousin is `[R:a-failed-step-releases-what-came-before]`.

## A repeating task that throws once never runs again [R:a-repeating-task-catches-its-own-errors]

> Written down from Commits kafka 6145974fef; micrometer 175cc7b58; jedis 6e5a3934; resilience4j bdae34ae; jetty.project c07bab8a05 -- read 2026-12-23.

The executor keeps the exception in the `ScheduledFuture` and cancels the rest. Nobody reads that future.

```java
timer.scheduleAtFixedRate(this::push, 0, 10, SECONDS);   // throws on run 3: 3 runs, no log line

timer.scheduleAtFixedRate(() -> {
    try {
        push();
    } catch (Throwable t) {
        log.error("push failed, next try in 10 s", t);
    }
}, 0, 10, SECONDS);
```

* **Catch inside the task, around all of it.** Log the failure and return: the next run is the retry.
* **Catch `Throwable` here.** An `Error` ends the schedule as well, and `catch (Exception e)` misses it. This
  is the outer edge of a thread, the one place where so wide a catch is right.
* **Do not use `java.util.Timer`.** One task that throws ends its thread, and with it every other task. The
  next `schedule` call fails with "Timer already cancelled".
* **A listener that the task calls is part of the task.** In Jedis the listener threw, not the check.
* **Report the last success, not only the errors.** A number that stops moving is what a dead task looks like.
* **`submit()` hides an exception in the same way.** Use `execute()` if you will not read the future. Error
  Prone's `FutureReturnValueIgnored` finds both.
* **Test it**: throw on the second run, and assert a third.

Failure-mode check: **after this task fails once, what makes it run again?**

For a worker that others wait for see `[R:a-worker-that-stops-tells-its-waiters]`; for the narrow catch
everywhere else, `[R:exceptions-name-what-failed]`.

## A path optimised on yesterday's inputs deoptimises when today's arrive [R:a-speculated-path-deoptimises-when-the-input-changes]

> Written down from Aleksey Shipilev, "JVM Anatomy Quarks", on profile pollution, inlining and deoptimisation; HotSpot's uncommon-trap mechanism; corrected 2026-12-23 on JDK 25, from one run of a path warmed with and without the unusual input.

A JIT does not compile your code. It compiles a bet about your code, and the bet is settled at the
moment it stops being true.

HotSpot compiles on profile, and each assumption gets a cheap guard:

| The profile says | So the compiled code |
|---|---|
| this call site has seen one receiver type | inlines it |
| this branch has never been taken | does not contain it |
| this field has never been null | skips the check |
| no subclass has been loaded | assumes there is none |

When a guard fails, the frame is deoptimised: an uncommon trap, interpreter frames rebuilt from the
compiled ones, interpreted execution, and a wait to be recompiled with the new profile.

The assumptions break when the input changes: the unusual order type, the first exception of the day, a
new venue's message format, a second implementation of an interface loaded at hour six. So the path's
worst latency lands on its least ordinary event, which is generally the event that mattered most.

* **Warm the path with the unusual cases as well as the common ones.** A warm-up built only from
  typical traffic produces a profile that typical traffic confirms and atypical traffic destroys. Load
  tests with average traffic reproduce none of this.
* **Keep hot call sites monomorphic, on purpose.** A megamorphic interface call on the hot path is a
  permanent inlining barrier, not a one-off trap.
* **Load the classes the path will need before the path is live.**
* **Treat a lambda or a dynamic call site added to a hot path as a new profile**, to be earned again.
* **Leave JFR on to record deoptimisations.** They are silent by default: nothing is logged, no metric
  moves, and the only trace is a latency outlier that looks like a collection pause or a scheduling
  delay. `-XX:+PrintCompilation` also says what happened, at more overhead. So does
  `-XX:+UnlockDiagnosticVMOptions -XX:+TraceDeoptimization`; without the first flag the JVM does not start.
* **Expect the first unusual input to cost a thousand times the usual one.** A path of 100 ns took 178 µs on
  its first negative number. Warmed with both kinds it took 2 µs.

Failure-mode check: **what has the JIT assumed about this path, and what happens the first time one of
those assumptions is false?** If nobody knows what was assumed, that is the finding. The assumptions
are readable, and reading them is the work.

Matching the warm-up to the traffic is `[R:a-measurement-matches-the-regime-it-reports]`.

## A collection view is a window onto someone else's data [R:a-view-is-not-a-copy]

> Written down from Corrected 2026-12-23 on JDK 25, from each factory method named here.

Know whether you are holding data or a window onto data. The static type is `List<T>`
either way and will never tell you.

The library returns views far more often than most code assumes, and each has its own way
of surprising:

* **`Arrays.asList(a)`** is a fixed-size wrapper *over the array*. `set` writes through to
  the array; `add` and `remove` throw `UnsupportedOperationException`. `List.of(...)` is
  immutable and independent, and is usually what was meant.
* **`list.subList(from, to)`** is a live window. Writes go through, and any structural
  change to the parent makes the sublist throw `ConcurrentModificationException` on its
  next use — including the common idiom of taking a sublist and then clearing the parent.
* **`map.keySet()`, `values()`, `entrySet()`** are views. `keySet().remove(k)` removes the
  entry from the map. That is occasionally what you want and always worth being deliberate
  about.
* **`Collections.unmodifiableList(l)`** wraps without copying: the wrapper refuses writes
  and the original still works, so it defends against the caller and not against you. It
  is not a defensive copy, which is why `[R:no-reference-to-internals-escapes]` reaches for
  `List.copyOf` instead.
* **`List.copyOf(l)`** is the copy. It refuses a `null` element with a `NullPointerException`.
* **`Stream.toList()`** is unmodifiable; **`collect(Collectors.toList())`** gives no such
  guarantee and may or may not be. Do not rely on either being mutable.

So state which you want at the point you create it. `List.copyOf` when the receiver must be
independent, the view when sharing is the intent and the lifetime is short. A view stored
in a field is the shape to look at hardest: it outlives the expression that made it, and
the backing collection can change under it at any point afterwards.

The same distinction governs iteration. Modifying a collection while iterating it usually throws
`ConcurrentModificationException` even single-threaded, because the iterator is a view too. Not
always: remove the last but one element of an `ArrayList` and the loop ends early, without a word
— use `removeIf`, or iterate a copy, or collect the removals and apply them after.

Failure-mode check, for any collection received or returned: **if somebody writes to this,
what else changes?** If you cannot answer without opening the factory method's Javadoc,
copy it.

## A wrapper type costs an object until escape analysis removes it [R:a-wrapper-type-is-not-free-here]

> Written down from Corrected 2026-12-23 on JDK 25, from an allocation count of five shapes.

Give domain concepts their own types here too — an `OrderId` that cannot be passed where
an `AccountId` belongs is worth as much in Java as anywhere. But do not carry over the
*cost* argument with the *design* argument, because only one of them travels.

In Rust a newtype is a compile-time construct: `struct OrderId(u64)` is a `u64` at run
time and the compiler proves it. In Java, `record OrderId(long value)` is an **object** —
a header, a field, a reference to chase, and a separate cache line from whatever pointed
at it. The JIT can remove it: escape analysis plus scalar replacement will flatten a
wrapper that provably does not escape its compilation unit, which covers a great deal of
ordinary code. What it does not cover is the case you care about — a wrapper stored in a
field, put in a collection, handed across a method the JIT declined to inline, or in an
array, where `OrderId[]` is an array of pointers and `long[]` is an array of numbers.

So the discipline splits by where the value lives:

* **At an API boundary, and anywhere correctness is the concern**, use the wrapper. The
  swapped-argument bug it prevents is worth an allocation the JIT will usually remove
  anyway.
* **Inside a hot loop, in a large array, or in a per-message structure**, measure before
  assuming the wrapper vanished. This is `[R:verify-the-abstraction-compiled-away]`
  arriving in a language where the optimiser's decision is dynamic. Ask
  `ThreadMXBean.getCurrentThreadAllocatedBytes()` before and after, or a JFR allocation profile, and
  `-XX:+UnlockDiagnosticVMOptions -XX:+PrintInlining` for the reason. The escape-analysis printout
  exists only in a debug build of the JVM. The answer can differ between runs of the same binary.
  On JDK 25 a wrapper used and dropped cost 0 bytes, one stored in a field 24, and one in an
  `OrderId[]` 28 against 8 in a `long[]`.
* **Where it does not vanish and the budget is real**, keep the primitive and put the
  safety somewhere that costs nothing — a named parameter, a builder, a static factory
  whose signature cannot be called wrongly.

The version of this rule that is coming is worth knowing about rather than waiting for:
Project Valhalla's value classes are designed to make exactly this wrapper flatten by
specification instead of by the optimiser's discretion. Until the code runs on a JVM where
that is true, the cost is dynamic and must be measured rather than assumed.

Failure-mode check, before wrapping a primitive on a path with a budget: **does this
object still exist after the JIT has finished, and what told me?** "It is just a wrapper"
is the Rust answer, and it is the one that does not transfer.

## Widen before you multiply or add, and test a limit by subtraction [R:an-int-sum-wraps-without-a-word]

> Written down from Commits tomcat 05de4e7a6f; lettuce 3acddf50, d87474ff; lucene 8506598d7a; flink ea273d29db; pulsar aed1fec3b9 -- read 2026-12-23.

Java integers wrap without an error. The type you assign to does not matter, only that of the operands.

```java
long ms = days * 24 * 60 * 60 * 1000;            // int days = 30 gives -1702967296
long ms = (long) days * 24 * 60 * 60 * 1000;     // 2592000000

if (end + count > limit) grow();                 // false when the sum wrapped: -1794967296
if (count > limit - end) grow();                 // true

long wait = Math.min((long) (1000 * Math.pow(2, 70)) + 500, 60_000);     // negative
```

* **Cast the first operand, not the result.** `(long) (a * b)` widens after the damage.
* **Compare by subtraction** when both sides are known not to be negative.
* **Treat `Integer.MAX_VALUE` as "no limit".** Adding 5 to that setting gave a negative limit, which even an
  empty queue exceeds (lettuce 3acddf50).
* **Cap a delay before you add to it** (`[R:a-wait-is-capped-before-it-grows]`). A cast from `double` stops at
  the maximum, and the next addition wraps.
* **Use `Math.addExact`, `multiplyExact` and `toIntExact`** where a wrap is a bug. They throw. A plain
  `(int) (1L << 32)` is 0.
* **Never compare by `x - y`.** It sorted 2000000000 before -2000000000. Write `Integer.compare`.
* **Use `Math.floorMod` for a slot from a hash.** `Math.abs(Integer.MIN_VALUE)` is negative.
* **Let `Duration` and `TimeUnit` do the units**, and test with the largest setting you accept.

Failure-mode check: **with the largest values that can arrive here, is every step still in range?**

This ran on JDK 25. Go says the same in `[R:an-integer-conversion-wraps-silently]`.

## When you catch an interrupt, throw it on or set the flag again [R:an-interrupt-is-passed-on]

> Written down from Commits netty 7ba7da0f0; caffeine 9aee1dfb, c6bbcd0d; guava 8f0350a21; spring-framework 7565c51dc5, 66125a569e; kafka f51696cdbe, 1fd9dd5805; redisson 2644b2b57, c1b02f29e, f96b1e409; agrona 853c1dbd; elasticsearch b93625360f7, 4e553c2eae7; tomcat 208f0e537a, d9cb0b0635 -- read 2026-12-23.

Throwing `InterruptedException` clears the thread's flag. If you catch it and go on, nobody above you can
see that the thread was asked to stop.

```java
try {
    item = queue.take();
} catch (InterruptedException e) {
    Thread.currentThread().interrupt();   // the flag is back for the caller
    return Optional.empty();              // and this method stops
}
```

* **Declare `throws InterruptedException`** if you can. Restore the flag where the signature does not allow
  that.
* **`catch (Exception e)` and `catch (Throwable t)` catch it too.** Guava, Caffeine and Spring had missed
  it there. Test for it before you log.
* **Do not go round a loop again with the flag set.** The next blocking call throws at once: 28,000 turns in
  100 ms. Tomcat's pool never closed that way. Leave the loop, or remember the interrupt and restore the flag
  after it.
* **`LockSupport.park()` returns on an interrupt without an exception**, and at once every time after that,
  because the flag stays set. Check the condition and the flag.
* **Never interrupt a thread that reads a shared `FileChannel`.** The interrupt closes the channel for every
  reader. Elasticsearch did it with `shutdownNow()`; `shutdown()` lets the read finish.
* **Undo what you took.** After an interrupted wait, ask whether the permit, the lock or the renewal timer
  may still arrive, and give it back if it does (`[R:a-permit-is-given-back-once-on-every-path]`).
* **Cleanup that blocks fails under a set flag.** Kafka's `close()` gave up after one poll, and
  `ExecutorService.close()` interrupts the tasks it was to wait for. Clear the flag, close, then restore it.
* **A callback from outside can throw it unchecked**, from Kotlin or a sneaky throw. Guard the call.
* **`cancel(true)` on a `CompletableFuture` interrupts nobody.** The task runs on. The `Future` that
  `ExecutorService.submit` returns does interrupt it.
* **Test with `Thread.currentThread().interrupt()` before the call**, and assert the flag after it.

Failure-mode check: **after this catch block, how does the code above learn that it must stop?**

Error Prone's `InterruptedExceptionSwallowed` finds the wide catch and says nothing about an empty
`catch (InterruptedException e)`. Which exceptions to catch is `[R:exceptions-name-what-failed]`. The Rust
and Python cousins are `[R:a-dropped-future-stops-at-its-await]` and
`[R:a-cancelled-await-leaves-shared-state-whole]`.

## A resource is closed by the construct that opened it, on every path [R:close-what-you-open]

> Written down from Commits netty 9dde43000; kafka 412363e818 -- read 2026-12-23, for what was added that day; corrected 2026-12-23 on JDK 25, from commit elasticsearch edd388ef635.

Open a resource in a `try`-with-resources header and nowhere else. The construct closes on
every exit, in reverse order, and — the part a hand-written `finally` cannot do — it keeps
the original exception when the close also fails.

```java
try (var conn = pool.take(); var stmt = conn.prepare(sql)) {
    return stmt.execute();
}
```

The failure that a `finally` block introduces is worth stating plainly because it looks
correct. If the body throws and `close()` also throws, the `finally`'s exception replaces
the body's: the program reports a failure to close a connection and says nothing about the
query that failed first. Try-with-resources instead **suppresses** the close failure and
attaches it to the original, so both survive and the cause is the one you wanted. A leak
costs you a handle; a lost cause costs you the investigation.

Cases where the construct does not apply and the discipline still does:

* **A resource whose lifetime is a field**, not a block — a pool, a client, an executor.
  The owning object becomes `AutoCloseable` and the discipline moves up a level; the thing
  to refuse is a field that is opened and never closed by anyone in particular.
* **A resource you hand on.** Until the new owner has it, it is yours: if the constructor that should
  take it throws, close it. Netty lost an accepted socket that way (9dde43000), and Kafka a remote
  stream whose `finally` tested the wrong condition (412363e818).
* **An `ExecutorService`** is `AutoCloseable` since JDK 19: `close()` stops new tasks and waits for the
  running ones, without a limit. Where the wait needs one, `shutdown()` then `awaitTermination()` then
  `shutdownNow()` is the sequence. With none of them, idle non-daemon threads hold the JVM up; `shutdown()`
  alone lets it exit, and waits for nobody.
* **Two resources, two variables.** In `try (var w = new Wrapper(new FileInputStream(f)))` nobody closes the
  file if the wrapper's constructor throws.
* **A constructor that has opened something and then fails** closes it itself: the caller has no object to
  close. Elasticsearch leaked an index store this way (edd388ef635).
* **A `Stream` over a file** (`Files.lines`, `list`, `walk`, `find`) holds a handle and must be
  closed. It looks exactly like the ones that need no closing. Error Prone's `StreamResourceLeak` finds it.

Do not reach for a finalizer or `Cleaner` as the primary mechanism. They run at an
unspecified time or never, and they exist to catch the case where the discipline already
failed.

Failure-mode check, for every resource: **which construct closes this if the next line
throws?** If the answer is a `close()` call further down the method, nothing does.

## A class is final, or its inheritance is designed and documented [R:design-for-inheritance-or-forbid-it]

> Written down from Corrected 2026-12-23 on JDK 25, from JEP 513, and an override called from a constructor.

Make the class `final` unless you have designed for a subclass, and if you have, say
exactly what a subclass may override and what it must not.

Inheritance is not the reuse mechanism it looks like. A subclass depends on which of the
superclass's methods call which others — `addAll` calling `add` is the canonical example
— and that is an implementation detail the superclass is entitled to change in a patch
release. So a working subclass breaks when the parent is refactored, without either author
doing anything wrong. Composition does not have this property: a wrapper depends on the
public contract and nothing else.

The constructor case is worse than fragile, it is broken from the start. A constructor
that calls an overridable method runs the subclass's override **before the subclass's own
fields are assigned**, so the override sees `null` and `0` in fields it declared `final`
and initialised. (A constant such as `final int n = 5` is copied in by the compiler and hides
the bug in a test.) By default nothing warns; `javac -Xlint:this-escape` does, for a public class
that others can extend. Since JDK 25 the subclass may assign its fields before `super()`, and then
the override sees them. This is the same publication hazard
`[R:no-reference-to-internals-escapes]` names as `this` escaping, reached by a route that
looks like ordinary method dispatch — and `[R:publish-safely-or-not-at-all]` is why it
matters even when there is only one thread.

So:

* **`final` by default** on classes, and on any method a subclass has no business
  replacing. Sealing (`[R:seal-the-alternatives]`) is the stronger form where the set of
  subtypes is closed and known.
* **Never call an overridable method from a constructor**, an initialiser, or `clone()` or
  `readObject()`, which are constructors wearing other names.
* **If a class is designed for inheritance**, document the self-use: which methods call
  which, which are safe to override, what a subclass must call. That documentation is part
  of the contract, and the cost of it is the honest reason most classes should be `final`
  instead.
* **Prefer composition.** A wrapper that holds the instance and forwards is longer to
  write, immune to the parent's internals, and the thing to reach for when the motivation
  was reuse rather than substitutability.

Failure-mode check, for every non-final class: **which of my methods call each other, and
would a subclass overriding one of them still be correct after I reorder them?** If that
cannot be answered, the class was extensible by accident.

## Measure elapsed time with System.nanoTime(), and compare by subtracting [R:elapsed-time-is-a-nanotime-difference]

> Written down from Commits kafka dedacd06e4; netty 985656314; tomcat 4e27e0086f, 363edc980c; jetty.project c34483e52b; flink 3c789bf937; elasticsearch ea7df12e5ea; grpc-java bd87b3f73 -- read 2026-12-23.

The wall clock is set, corrected and stopped with the virtual machine. `nanoTime` only counts.

```java
long start = System.nanoTime();
work();
Duration took = Duration.ofNanos(System.nanoTime() - start);

if (System.nanoTime() - deadline >= 0) { ... }   // right
if (System.nanoTime() >= deadline) { ... }       // wrong once the counter has wrapped
```

* **Use `nanoTime` for timeouts, retries, rates and measurements.** `currentTimeMillis` and `Instant.now()`
  say when something happened, for a log or a person.
* **Subtract first, then compare with zero.** The value starts anywhere, also below zero, and may wrap.
  With a start 5 below `Long.MAX_VALUE`, `a < b` is false for a `b` 10 later, and `a - b < 0` is true.
* **0 is an ordinary value of it.** Do not use it for "not started".
* **Never store it or send it.** It means nothing in another process.
* **Expect a difference of 0.** The clock of the machine may be coarse. Do not divide by it unchecked.
* **For time that must survive a restart, store the wall-clock instant**, and accept that it may jump.
* **Pass the clock in** as a `LongSupplier`, and a test needs no `sleep`.

Failure-mode check: **if the clock were set back one hour now, what would this code do?**

Python and JavaScript say the same in `[R:a-datetime-carries-its-zone]` and
`[R:a-date-string-says-its-zone]`. No sentinel value: `[R:no-sentinel-values]`.

## equals and hashCode are one decision, and a mutable key breaks both [R:equality-is-one-contract]

> Written down from Corrected 2026-12-23 on JDK 25, from commits lucene fadd63e0eb, pulsar f56ae72565.

Decide equality once, implement both halves in the same change, and derive them from
fields that cannot change while the object is reachable from a collection.

The contract is mechanical: equal objects must have equal hash codes. Break it and a
`HashMap` looks in the wrong bucket, so `get` returns null for a key it contains and
`remove` cannot find an entry to remove -- a leak whose size grows with traffic. At run time
nothing detects this. The compiler can: `javac -Xlint:overrides` reports `equals` without
`hashCode`, and `-Werror` makes it a stop.
The collection is behaving exactly as specified; the specification was
handed an object that lied.

The mutable-key half is the one that survives review, because the class is correct when
it is written and becomes wrong when someone adds a setter. An object whose `hashCode`
depends on a field that is later mutated has moved bucket without the map being told, and
is now unreachable through the very key it is filed under. **So a type used as a key is
immutable, or it is not used as a key.** A `record` gives you both halves generated from
the components and final fields by construction, which is why it is the default shape for
a value type and why hand-writing these two methods should feel like a decision rather
than boilerplate.

**A record is only as good as its components.** Two records with equal `byte[]` components are not
equal, because arrays compare by identity. A record with a list in it is lost from its set as soon
as the list grows.

Two more that follow from the same contract and are worth stating because each has its
own way of going wrong:

* **`compareTo` must agree with `equals`** wherever the type reaches a `TreeMap` or a
  sorted set, which use ordering and never call `equals` at all. A comparator saying two
  objects are equivalent while `equals` says they differ produces a set that silently
  holds one of them.
* **Inheritance and equality do not compose.** An `equals` written with `instanceof`
  accepts a subclass and is then asymmetric; one written with `getClass()` is symmetric
  and rejects every subclass. There is no third option, which is one of the reasons
  `[R:design-for-inheritance-or-forbid-it]` prefers `final`.

Failure-mode check, before a type is used as a key or put in a set: **which fields does
its equality read, and can any of them change while it is in there?**

This is `[R:make-illegal-states-unrepresentable]` where the language will not help: Java
cannot stop you writing an inconsistent contract, so the remedy is to generate it
(`record`) rather than to write it carefully.

## Catch what you can answer; never catch Exception [R:exceptions-name-what-failed]

> Written down from Commits netty 7ba7da0f0; caffeine 9aee1dfb, 0aab7718; kafka 1fd9dd5805 -- read 2026-12-23, for what was added that day.

A `catch` clause is a claim that you can do something about what you caught. Catch the
type you can answer and let the rest go up.

`catch (Exception e)` claims you can answer everything, which is never true: it absorbs
the `IllegalStateException` from a bug three frames down and the
`InterruptedException` that was asking the thread to stop, and it treats both the same as
the `IOException` the author was thinking about. The narrower the caught type, the more
the code says. Multi-catch (`catch (IOException | TimeoutException e)`) is how you handle
two without widening to their common supertype.

Three refusals that carry most of the value:

* **Never swallow.** An empty catch block, or one that logs and continues, converts a
  failure into a wrong answer computed quickly. If there is genuinely nothing to do,
  rethrow; if the method cannot throw, that is the design problem to fix rather than to
  hide.
* **Never lose the cause.** `throw new ServiceException("failed")` discards the stack that
  says why. Wrapping is fine and often right — `throw new ServiceException("loading " + id, e)`
  — as long as the cause travels. A chain printed once at the edge is worth more than
  every layer restating what the layer beneath it already said.
* **Never catch `InterruptedException` without restoring the flag.** Either propagate it or
  `Thread.currentThread().interrupt()`; absorbing it silently is how a shutdown request
  disappears and a thread pool refuses to stop.

The interrupt flag is the one that experts still lose. In 2026 netty (7ba7da0f0), caffeine (9aee1dfb,
0aab7718) and kafka (1fd9dd5805) each repaired it: in a wait loop, around a user's callback, and in a
shutdown that stopped half-way. Restore the flag, and finish the cleanup first.

On checked exceptions, the choice is about the caller, not about taste: a condition the
caller can plausibly recover from is checked, and a programming error — a broken
precondition, an impossible state — is unchecked. The failure mode to avoid is declaring
`throws Exception`, which is checked in form and unanswerable in practice, and the one to
avoid next is making everything unchecked so the signature stops mentioning failure at
all. That is the Rust library's ban on erasing a typed error contract, arriving in a
language where the erasure is free and needs no crate. (Named in prose rather than by
tag: that rule has graduated to a hook, and citing a retired rule is a `lint` finding —
the same precedent `[R:doc-currency]` set.)

Exception types are types. One per condition a caller could treat differently, each
carrying the values that identify the instance — the id, the path, the elapsed time — so
one log line is enough to act on rather than the start of an investigation. A message
built by string concatenation with no fields is prose wearing a class name.

Failure-mode check, at every `catch`: **what will this clause do with a failure I have not
thought of?** If the answer is "the same thing", the caught type is too wide.

## Comparing boxed numbers with == works until the value exceeds 127 [R:identity-is-not-equality-for-boxes]

> Written down from Corrected 2026-12-23 on JDK 25, from the comparisons named here.

`==` on a reference asks whether these are the same object. On a boxed number or a string
that is almost never the question, and the language will not stop you asking it.

What makes this a rule rather than a known gotcha is *where* it is wrong. `Integer` caches
boxes for −128 to 127, so `==` returns the right answer for every small value and the
wrong one above it:

```java
Integer a = 127, b = 127;   a == b   // true
Integer a = 128, b = 128;   a == b   // false
```

A unit test written with an id of `1` or a quantity of `10` passes forever. Production
arrives with an order id of 5000 and the comparison silently starts returning false — and
it returns false *correctly*, in the sense that the two really are different objects, so
there is nothing to find in a debugger except two values that look identical.

String literals behave the same way for the same reason: literals are interned, so `==`
works for them and fails for any string that was built, read from a socket, parsed, or
concatenated at run time.

So:

* **Use `equals`** — or `Objects.equals(a, b)`, which also handles a null on either side
  and is the right default at a boundary where either may be absent
  (`[R:null-is-not-a-value]`).
* **Keep both sides one type.** `Objects.equals(1L, 1)` is false: a `Long` never equals an `Integer`. It
  compiles without a word. Error Prone's `EqualsIncompatibleType` finds it.
* **Use primitives where the value cannot be absent.** `int` rather than `Integer` removes
  the question entirely, along with the allocation and the possible
  `NullPointerException` on unboxing. A boxed type in a field or a signature should be
  there because absence is meaningful, not by default.
* **Compare enums with `==`** — that one is correct, deliberate, and null-safe, which is
  part of why enums are the right shape for a closed set
  (`[R:seal-the-alternatives]`).
* **Never unbox in a comparison chain.** `Integer x = null; if (x == 1)` throws; the
  unboxing is invisible in the source.

Failure-mode check, at every `==` between two references: **is this asking about identity?**
If the answer is that it is asking whether the values are the same, it is the wrong
operator and it will pass the tests.

## A class that hands out its own mutable state has no invariant [R:no-reference-to-internals-escapes]

`private` is about who may *name* the field, not about who may change what it points at.
A getter returning the field hands out the field.

```java
private final List<Leg> legs;

public List<Leg> legs() { return legs; }               // callers can add to your order
public List<Leg> legs() { return List.copyOf(legs); }  // they cannot
```

Same access modifier, same `final`, opposite guarantees. `final` on a reference field
freezes the reference and says nothing about the object at the end of it, which is the
distinction that makes this worth a rule: a class can be entirely `private final` and
entirely mutable from outside.

Copy on the way in as well as on the way out. A constructor that stores the caller's list
has given the caller a handle to its own state, so the object can be mutated after
construction by code that has nothing to do with it — and the defect surfaces far from
both. `List.copyOf`, `Map.copyOf` and `Set.copyOf` do the copy and return something
unmodifiable in one step; `Collections.unmodifiableList` wraps without copying, so the
original still works as a back door and the wrapper is a view rather than a defence
(`[R:a-view-is-not-a-copy]`).

Two Java-specific escapes that are easy to miss:

* **A record's components are shallow.** A record with a `List` component is not immutable;
  it has a final reference to a mutable list, and the generated accessor returns it. Copy in
  the compact constructor, or the record is a value type in name only.
* **`this` escaping during construction.** Registering a listener, starting a thread, or
  calling an overridable method from a constructor publishes a half-built object — the
  fields assigned after that point are not yet visible, and a subclass's override runs
  before its own fields are initialised. The object exists before it is finished; do not let
  anyone else learn about it until it is.

Failure-mode check, for every method returning a reference and every constructor taking
one: **can the caller change what this points at, and would the class survive it?**

`[R:private-fields-only]` is the same argument in Rust and the two are deliberately
separate: satisfying that one is nearly automatic there and is only the first half here.

## Never return null to mean absent [R:null-is-not-a-value]

A method that can return nothing says so in its type. `null` does not say it; it only
does it.

The contract is the whole problem. `Order find(String id)` and `Order get(String id)` have
the same signature, and one of them returns `null` on a miss while the other throws --
the caller cannot tell which without reading the body, so it either checks everywhere or
checks nowhere, and both are wrong. `Optional<Order>` states the answer in the type: the
caller cannot reach the value without deciding what absence means.

Three shapes, and the right answer differs:

* **A method that may legitimately find nothing** returns `Optional<T>`. Use it at the
  return position and nowhere else -- an `Optional` field costs a second allocation and a
  second dereference on every read, and an `Optional` parameter forces every caller to wrap,
  which is three states (`null`, `empty`, `present`) where the signature promised two.
* **A method returning a collection** returns an empty one, never `null`. `Collections.emptyList()`
  allocates nothing and removes the check entirely; a null collection makes the caller write
  a guard before a loop that would have run zero times by itself.
* **A method that cannot meaningfully continue** throws. Absence and failure are different
  answers and must not share a return value.

Accepting `null` is a separate decision from returning it. At an API boundary, reject it
loudly -- `Objects.requireNonNull(x, "x")` in the constructor -- so the failure lands at
the boundary that was handed the bad value rather than at the first dereference three
layers in. That is `[R:parse-dont-validate]` in a language whose type system will not
carry the witness: the check happens once, at the perimeter, and the field is trusted
afterwards because nothing else can write it (`[R:private-fields-only]`).

Where the codebase tolerates nullable references, annotate them and turn the analysis on.
`@Nullable`/`@NonNull` with a checker in the build is the difference between a convention
and a control; unenforced annotations are comments that look like types
(`[R:guarantee-needs-a-reader]`).

Failure-mode check, for any reference-returning method: **what does the caller do on a
miss, and what in the signature told them?** If the answer is a Javadoc line, nothing told
them.

This is `[R:no-sentinel-values]` in the language where the sentinel is built into every
reference type, which is why it needs its own rule rather than an instance of that one:
you cannot stop `null` existing, only stop it meaning something.

## An object handed to another thread is published safely, or it arrives half-built [R:publish-safely-or-not-at-all]

> Written down from Corrected 2026-12-23 on JDK 25, from JLS 25 section 17.4.5; commits tomcat f8e17ffa5a, elasticsearch fe3228a99ab.

Handing a reference to another thread is not the same as handing it the object. Name the
edge that makes the fields visible, or the reader may see the reference before the
contents.

The failure is specific and not intuitive: a thread can observe a **non-null** reference to
an object whose final assembly it cannot yet see, because the writes that filled the fields
and the write that published the pointer are not ordered with respect to each other. The
reader gets a real object with zeros and nulls in it. Nothing throws at the moment of
publication; the NullPointerException happens later, in code that did check for null, on a
field that was definitely assigned.

The mechanisms that establish the edge, cheapest first:

* **`final` fields.** A field assigned in the constructor and never after is guaranteed
  visible to any thread that sees the reference, without synchronisation — provided `this`
  did not escape during construction, which is exactly what
  `[R:no-reference-to-internals-escapes]` forbids and is why the two rules are not
  separable in practice. An immutable object with all-final fields is safe to hand to
  anyone, and this is the reason to prefer one.
* **`volatile`**, for the mutable case: a write to a volatile field happens-before every
  subsequent read of it, which publishes everything written before it.
* **A lock**, an `AtomicReference`, a `ConcurrentHashMap`, or a `BlockingQueue` — each
  carries the edge as part of its contract. This is why handing an object through a proper
  queue is safe and handing it through a plain field is not.
* **Starting the thread.** Everything the starter wrote before `Thread.start()` is visible to the new
  thread, and everything the thread wrote is visible after `join()`. A task given to an executor sees what
  was written before the submit. A write *after* the start has no such edge.
* **`VarHandle`** where the ordering must be stated precisely rather than taken at
  `volatile`'s strength.

What does **not** establish it: a `synchronized` block the reader does not also enter, a
`HashMap` shared between threads, a plain field assigned "long before" a thread that is already
running reads it, and "it works every time we run it" — which is
`[R:verify-ordering-on-the-weakest-target]` arriving in Java, since x86 hides most of this
and aarch64 does not. Most, not all: with two plain fields, jcstress on x86 saw the flag
without the data 37,740 times in 104 million runs. Run jcstress, not a loop of your own.

Failure-mode check, for every object crossing a thread boundary: **what happens-before
edge makes its fields visible, and can I name it?** If the answer is that the reference is
assigned earlier than the reader looks, that is an argument about time, and the JMM makes no
promises about time.

## A closed set of alternatives is a sealed hierarchy, matched exhaustively [R:seal-the-alternatives]

> Written down from Corrected 2026-12-23 on JDK 25, from the same switches compiled before and after a case was added.

When the set of cases is fixed, say so in the type and let the compiler find every place
that must decide.

```java
public sealed interface Order permits Limit, Market, Stop {}

// no default: adding a permitted type stops this compiling
String describe(Order o) {
    return switch (o) {
        case Limit l  -> "limit at " + l.price();
        case Market m -> "market for " + m.quantity();
        case Stop s   -> "stop at " + s.trigger();
    };
}
```

The value is entirely in what it refuses. An open interface can gain an implementation in
another module, so no switch over it can ever be complete and every one needs a `default`
— and a `default` is a decision taken in advance on behalf of a case that did not exist
yet, which is the definition of a decision nobody made. Sealing closes the set, and an
exhaustive `switch` over a sealed type is then checked: add a permitted subtype and every
incomplete switch **fails to compile**, which is the report you want and the one no test
gives you.

So the shape to reach for is a sealed interface whose permitted types are records: the
cases are closed, each carries exactly its own data, and none carries a field belonging to
another. The shape to stop writing is the one it replaces — a class with a `type` field
and eight nullable columns, seven of which are null for any given instance, where the
combinations that cannot occur are representable and guarded by convention.

Two disciplines follow:

* **Never write `default` over a sealed type**, and do not add one to silence a warning.
  It converts a compile error into a runtime branch, which is the whole guarantee,
  discarded for a line. Where a genuine catch-all is needed, name the remaining cases.
* **An `enum` is the degenerate case and gets the same treatment**, in a switch *expression*. A switch
  *statement* over an enum compiles with a case missing and does nothing for it, in the arrow form too.
  Use the expression, or add `case null`, which makes the compiler check the statement. Error Prone's
  `MissingCasesInEnumSwitch` finds the rest.
* **Recompile every user of the type.** A switch compiled before the new case was added throws
  `MatchException` at run time.

Failure-mode check, for any type with a set of alternatives: **what happens when somebody
adds a case tomorrow, and where does the compiler tell them what to update?** If nothing
tells them, the set was not closed.

`[R:make-illegal-states-unrepresentable]` is the general form and this is how Java spells
it; `[R:seal-closed-trait-sets]` is the same decision in Rust, where the mechanism is a
private supertrait rather than a `permits` clause.

## Implementing Serializable adds a constructor that checks nothing [R:serializable-is-a-second-constructor]

> Written down from Corrected 2026-12-23 on JDK 25, from the Java Object Serialization Specification on records.

`implements Serializable` is not a marker. It is a second, invisible, public constructor
that takes a byte array and performs no validation.

For a class, deserialization does not call your constructor. It allocates the object and writes the
fields directly from the stream, so every check the constructor makes — the non-null, the
range, the "these two fields must agree" — is skipped, and an attacker or a corrupted file
produces an instance the class's own author believes cannot exist. That is
`[R:private-fields-only]` and `[R:parse-dont-validate]` defeated by a language feature
rather than by anyone's code: the perimeter was built, and this walks around it.

**A record is the exception.** Its canonical constructor runs on every read, so a stream with
`lo` above `hi` fails with `InvalidObjectException`, where the same class read back happily with
its check never called. That closes the invariant hole and neither of the two below.

Two consequences beyond the invariant:

* **The field layout becomes a published API.** Once instances are serialized anywhere
  durable, renaming or removing a private field is a compatibility break. A `serialVersionUID`
  controls only whether the break is detected, not whether it happened.
* **Deserializing untrusted data is remote code execution**, not a theoretical risk. The
  stream chooses which classes to instantiate, and a gadget chain assembled from whatever
  is on the classpath does the rest. The JDK's own filtering
  (`ObjectInputFilter`) exists because the mechanism cannot be made safe by being careful
  with it.

So the default is: **do not implement it.** Where an object must cross a process boundary
or reach a disk, use an explicit format with an explicit parser — JSON, a schema, a binary
codec you wrote — so the reconstruction runs through a constructor and the perimeter
holds. The serialization format is then a decision with a version, rather than a shadow of
the class's private fields.

Where it cannot be avoided, make the type a record.
For a class, the obligations are real and none of them is optional: a
`readObject` that validates exactly what the constructor validates, `readResolve` for a
type that must be a singleton — an enum is `Serializable` correctly and for free, which is
one more reason to prefer one — and a declared `serialVersionUID` so the break is at least
visible. Treat every one of those as evidence that the type should not have been
serializable.

Failure-mode check, before adding the interface: **what does this class's constructor check,
and am I content for a byte stream to skip it?**

## Declare with const, use let to reassign, never var, and run everything in strict mode [R:a-binding-is-const-and-never-var]

> Partly held by lint:no-var + lint:prefer-const + lint:no-undef where the controls pack is installed; whether a script inside an HTML file is checked is held by this instruction alone, and without the pack so is the whole rule.

```js
for (var i = 0; i < 3; i++) later.push(() => i);   // 3, 3, 3: one variable
for (let i = 0; i < 3; i++) later.push(() => i);   // 0, 1, 2: a new one each time

function f() { totl = 5; }    // not strict: creates a global; strict: ReferenceError
```

* **`const` by default.** A reader then knows that the name never changes. It says nothing about the
  object behind it (`[R:readonly-is-a-compile-time-promise]`).
* **`let` where the name is really reassigned**, declared where it is first needed. Reading it before
  that line throws, where a `var` would give `undefined`.
* **Write modules.** An ES module and a class body are always strict. An old script or a CommonJS file
  is not, until `"use strict"` is its first statement. Set `"type": "module"` in `package.json`.
* **Do not start a value on the line after `return`.** The newline ends the statement, so
  `return` followed by an object on the next line returns `undefined`.
* **Let the linter hold it**: ESLint's `no-var`, `prefer-const`, `no-undef` and `no-unreachable`.

Failure-mode check, for a function made in a loop: **which variable does it see when it runs, and is
there one for each turn?**

## Pass an arrow that names its arguments, because the caller may send more than you expect [R:a-callback-receives-more-than-you-named]

> Partly held by lint:relearn/bare-callback + lint:max-params where the controls pack is installed; a wrapper typed `(...args: any[])` that passes on more than its caller sent is held by this instruction alone, and without the pack so is the whole rule.

JavaScript never checks how many arguments a call has. Extra ones are dropped, missing ones are
`undefined`, and neither is an error.

```js
["1", "2", "3"].map(parseInt)              // [1, NaN, NaN]: the index arrives as the radix
["1", "2", "3"].map((s) => parseInt(s, 10))
```

* **Write the arrow** when the function is not yours or has optional parameters. `map(String)` and
  `filter(Boolean)` are safe because each reads only its first argument.
* **An optional parameter added later is a breaking change** for each caller that passed the function
  by name. `map(formatPrice)` works until `formatPrice` takes a currency.
* **Take more than two parameters as one object**: `connect({ host, port, retry })`. A call then cannot
  swap two of them, and a missing one can be named in the error.
* **Refuse a missing required argument at the edge of a library**, where no type checker stands
  between you and the caller: `throw new TypeError("host is required")`.
* **A default applies only to `undefined`**, and not to `null` (`[R:nullish-is-not-falsy]`).

A method passed the same way loses its object as well (`[R:a-method-passed-is-unbound]`).

Failure-mode check, for each function passed by name: **what does the caller send as the second and
third argument, and what would mine do with them?**

## Finish your own bookkeeping before you call a function you were given, and catch what it throws [R:a-callback-you-were-given-can-throw]

> Partly held by lint:relearn/callback-last + pack-property:guarded-handler-never-throws where the controls pack is installed; a handler whose name the lint does not know, and your own steps in a caller further out is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits trpc 33ee2ba5, 296b6e47, 8ff8793e; socket.io 2403b880; undici ff68e0b7; hono 5e5b83d; and in Java resilience4j 2f3d998c -- read 2026-12-23.

A handler belongs to someone else. If it throws, the exception comes up through your code, and your
remaining lines do not run.

```js
// wrong: a throw in onMessage leaves the request pending for ever
onMessage(msg); pending.get(id)?.resolve(msg); pending.delete(id);

// right
pending.get(id)?.resolve(msg); pending.delete(id);
try { onMessage(msg); } catch (err) { reportError(err); }
```

* **Do your own steps first, call out last.** One step waits: say that a queue message is done only after its
  handler has succeeded, or a failure loses the message.
* **Do not swallow the error, and do not mistake it for your own.** socket.io caught it together with its
  decoder's errors, and dropped the connection. Report it: `reportError(err)` in a browser, or
  `queueMicrotask(() => { throw err; })` in Node, which has no `reportError`. That ends the process unless it
  has an `uncaughtException` handler, so a server passes the error to its logger.
* **An `async` handler fails later**, as a promise nobody holds. When it may be either, use
  `Promise.resolve().then(() => handler(msg)).catch(report)`.
* **Guard the handlers of errors too**: `onError`, an error formatter, a logger. In trpc a formatter that
  could not encode its result ended the server.
* **Call each handler once.** Clear the reference before the call, or keep a `done` flag.
* **One listener must not stop the next.** Catch inside the loop, not around it. In hono a throwing abort
  listener also skipped the built-in one that closes the stream.
* **Test with a handler that throws and one that rejects**, then send a normal message.

Failure-mode check, for each function you were given: **if it threw here, which of my lines would never
run?**

`[R:every-promise-is-awaited-or-handled]` covers your own promises. `[R:only-your-own-code-runs-under-a-lock]` is
the same distrust, for locks.

## A caught value is unknown: narrow it, chain the cause, and throw Errors that name what failed [R:a-caught-value-is-unknown]

> Partly held by lint:relearn/cause-kept + lint:@typescript-eslint/only-throw-error + compiler:TS18046 where the controls pack is installed; a cause lost in a helper that throws for you, and catching more than you can handle is held by this instruction alone, and without the pack so is the whole rule.

`throw` accepts any value, so a `catch` binding has no type the checker can promise. With
`useUnknownInCatchVariables` (part of `strict` since 4.4) it is `unknown`, which is the truth;
`catch (e: any)` puts the lie back.

```ts
try {
  await charge(order);
} catch (err) {
  if (err instanceof CardDeclined) return retryLater(order);
  throw new OrderFailed(order.id, { cause: err });   // keeps the original and its stack
}
```

* **Narrow before reading.** `instanceof` for your own classes, `err instanceof Error` before
  `.message`; anything else is reported as the unknown value it is (`String(err)`), not
  dereferenced.
* **Chain with `cause`** (ES2022): `new Error(message, { cause })`. Node and browser consoles
  print the chain; without it the original stack is gone and the log shows only the wrapper.
* **Throw `Error` subclasses that name the failure**, with the values as properties and `name`
  set, so a handler branches on the class and reads fields rather than matching a message
  (`[R:exceptions-name-what-failed]` in Java, `[R:errors-name-what-failed]` in Rust). Never
  throw a string: it has no stack.
* **Catch only what you can handle**, at the narrowest scope (`[R:catch-only-what-you-can-handle]`);
  a library `catch` that logs and continues reports every bug in its `try` as the failure it
  expected.
* **An expected failure can be a value.** Where the caller must handle it — a parse, a lookup —
  return `{ ok: true; value: T } | { ok: false; error: E }`, so the checker forces the handling
  (`[R:a-discriminated-union-ends-in-never]`), and keep exceptions for the unexpected.

`@typescript-eslint/only-throw-error` refuses throwing a non-Error, and
`use-unknown-in-catch-callback-variable` applies the same discipline to `.catch(...)` callbacks.

Failure-mode check, for every handler: **what can actually arrive in this binding, and what does
the handler do if it is not an Error?**

## A Date is an instant: parse only strings that state their offset, and do calendar arithmetic deliberately [R:a-date-string-says-its-zone]

> Partly held by lint:relearn/date-names-its-zone + pack-property:text-with-no-offset-is-refused where the controls pack is installed; the month that counts from 0, and a day taken as 24 hours is held by this instruction alone, and without the pack so is the whole rule.

A JavaScript `Date` is a count of milliseconds since the epoch — an instant, with no zone of its
own. Every method that formats or decomposes it applies UTC or the *machine's* local zone, and
the string parser chooses between them by the shape of the string:

```ts
new Date("2026-12-12")         // date-only ISO form: UTC midnight
new Date("2026-12-12T00:00")   // date-time with no offset: LOCAL midnight
new Date(2026, 11, 12)         // local; month 11 is December
```

Displayed in New York, the first is 11 December.

* **Strings that cross a boundary carry an offset**: ISO 8601 with `Z` or `+hh:mm`. Anything
  else goes through a function that decides its zone explicitly and refuses ambiguity
  (`[R:a-response-is-unknown-until-parsed]`); never hand an arbitrary string to `new Date()`,
  whose parsing of non-ISO forms is implementation-defined.
* **A calendar date is not an instant.** A birthday or a due date has no time and no zone; keep
  it as `"2026-12-12"` (a branded string, `[R:brand-a-domain-identifier]`) or a plain-date type,
  not as a `Date` at midnight somewhere.
* **Arithmetic in the right unit.** Durations in milliseconds; calendar steps — next month, the
  same time tomorrow — through a calendar-aware API: `Temporal` where the runtime provides it,
  otherwise a date library, because where daylight saving applies a day is not always
  86,400,000 ms.
* **Elapsed time uses `performance.now()`**, which is monotonic, not differences of
  `Date.now()`, which jumps when the clock is corrected.

`[R:a-datetime-carries-its-zone]` is the Python form.

Failure-mode check, for every date: **is this an instant or a calendar date, and in which zone
will this line interpret it?**

## A timer's delay is a minimum, and one over 24.8 days fires at once [R:a-delay-is-a-minimum-and-has-a-ceiling]

> Partly held by lint:no-restricted-globals + lint:no-restricted-imports + type:TS2345 where the controls pack is installed; time measured by counting ticks is held by this instruction alone, and without the pack so is the whole rule.

```js
setTimeout(renew, 30 * 24 * 60 * 60 * 1000);   // 30 days: over the limit, so it fires now
```

The delay is a signed 32-bit number of milliseconds, so the longest is 2,147,483,647, about 24.8 days.
Node prints a warning and uses 1. A monthly renewal then runs in a tight loop.

* **The same limit holds for `AbortSignal.timeout`** and for `setTimeout` from `node:timers/promises`. A
  request with a limit of 30 days is aborted at once.
* **Do not keep a long schedule in memory.** Store the due time, and look every few minutes for what is
  due. That also survives a restart, which a timer does not.
* **A delay is the earliest time, not the time.** The callback waits for whatever is running
  (`[R:a-long-task-blocks-every-other]`), and a browser slows the timers of a hidden tab to once a
  second or less.
* **Repeat async work with a loop, not `setInterval`**, which does not wait for a promise. The next run
  starts while the last is still going.

```js
while (!signal.aborted) { await poll(); await setTimeout(5_000, undefined, { signal }); }
```

Here `setTimeout` comes from `node:timers/promises`, and rejects when the signal aborts.
* **Measure elapsed time with `performance.now()`**, never by counting ticks
  (`[R:a-date-string-says-its-zone]`).
* **Call `unref()`** on a Node timer that should not keep the process alive.

Failure-mode check, for each timer: **can the delay pass 24 days, and what happens if the work outlasts
it?**

## Keyed data whose keys come from outside is a Map, never a plain object [R:a-dictionary-is-a-map]

> Partly held by lint:relearn/dictionary-is-a-map + compiler:TS2532 where the controls pack is installed; a read `o[key]` that finds `constructor`, and a merge done by a package is held by this instruction alone, and without the pack so is the whole rule.

A plain object inherits from `Object.prototype`. Used as a dictionary, its key space already
holds `constructor`, `toString` and `hasOwnProperty`, and assigning to `obj["__proto__"]`
changes the object's prototype instead of storing a key.

```ts
const counts: Record<string, number> = {};
counts[word] = (counts[word] ?? 0) + 1;          // word "constructor": starts from a function

const counts = new Map<string, number>();
counts.set(word, (counts.get(word) ?? 0) + 1);   // any string is just a key
```

The serious form is **prototype pollution**: a deep merge or a path-setter given keys from
outside, such as `__proto__.isAdmin`, writes onto `Object.prototype`, and every object in the
process gains the property.

* **`Map` for keys you do not control**: every string is a key, iteration follows insertion
  order, `size` is exact, and `get` returns `T | undefined` honestly.
* **Where an object is required** — a JSON payload, say — create it with `Object.create(null)`,
  test membership with `Object.hasOwn`, and reject `__proto__`, `constructor` and `prototype` in
  any merge or path-set.
* **An index signature hides misses.** `Record<string, T>` claims every lookup returns `T`; with
  `noUncheckedIndexedAccess` it says `T | undefined`, which is the truth
  (`[R:a-bundler-strips-types-it-never-checks]`).
* **A `Record` over a closed key union** — `Record<"read" | "write", Handler>` — is fine and
  checked: those keys are yours.

Failure-mode check, for every object indexed by a value from outside: **what happens when the
key is `__proto__`?**

## fetch resolves on a 404 or a 500 and sets no deadline: check ok, and pass a timeout [R:a-fetch-resolves-on-an-error-status]

> Partly held by lint:no-restricted-globals + lint:no-restricted-imports + pack-test:lib/http.ts where the controls pack is installed; retries with no limit, and another HTTP library that resolves on an error status is held by this instruction alone, and without the pack so is the whole rule.

`fetch` rejects when there is no response: no network, a refused connection, an abort. Any response at
all is a success to it, a 500 included.

```js
const res = await fetch(url, { signal: AbortSignal.timeout(5_000) });
if (!res.ok) throw new HttpError(res.status, url);
const order = parseOrder(await res.json());
```

* **Check `res.ok` before the body**, in one wrapper that the whole codebase calls, so that no caller
  can forget it. An error page parsed as JSON fails later, with a message about `<`.
* **Always pass a time limit.** To combine it with the user's own cancel, use
  `AbortSignal.any([scope.signal, AbortSignal.timeout(ms)])`. The limit covers reading the body too.
* **Tell the failures apart**: `TimeoutError`, `AbortError` when the caller gave up, and `TypeError`
  for a network fault. The second is not an error to report.
* **Retry only what is safe to repeat**: a `GET`, or a request with an idempotency key. Wait longer
  each time, add some randomness, and set a limit.
* **A body can be read once.** Read it into a variable, or `clone()` the response first.
* **Then parse it** (`[R:a-response-is-unknown-until-parsed]`). A 200 says nothing about the shape.

Failure-mode check, for each request: **what does this code do with a 500, and with a server that
never answers?**

## A regular expression with the g or y flag remembers where it stopped, so never share one between calls to test or exec [R:a-global-regex-keeps-its-place]

> Partly held by lint:relearn/stateful-regex where the controls pack is installed; a replacement string that is data and holds a `$`, and a kept pattern that a package exports is held by this instruction alone, and without the pack so is the whole rule.

A pattern with `g` or `y` is an object with state. `test` and `exec` start at its `lastIndex` and
move it after a match.

```js
const HAS_A = /a/g;
HAS_A.test("a");   // true
HAS_A.test("a");   // false: it started at index 1
HAS_A.test("a");   // true again
```

As a validator, it refuses every second valid input. A test that calls it once passes.

* **To ask whether a string matches, leave `g` off.** It has no use there.
* **To find every match, use `s.matchAll(re)`** or `s.replaceAll`. Both need the `g`, and neither leaves
  state behind. `matchAll` copies the pattern *with* its `lastIndex`, so it misses matches if a `test`
  had moved it. Give it a pattern of its own.
* **A loop over `exec` creates its pattern inside the function** that loops, and never leaves the
  loop early with a shared one.
* **In a replacement string, `$` is special**: `$&` is the match and `$1` a group. Where the
  replacement is data, pass a function: `s.replace(re, () => value)`.

Failure-mode check, for each pattern in a constant: **does it have `g` or `y`, and does any caller
use `test` or `exec`?**

## A key press can belong to the input method, so look at the composition before you act on it [R:a-key-press-may-belong-to-the-input-method]

> Partly held by lint:relearn/keys-through-own-key + pack-test:lib/own-key.ts where the controls pack is installed; a handler in a Vue or Svelte template, and an event name held in a variable is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits radix primitives ed3b0237; gitea ef529de0a, 58cd8244b; headlessui b98e642, dce2a1a; strapi b1e42fb746; material-ui 860fc72ef, c3d630917 -- read 2026-12-23.

A person who writes Japanese, Chinese or Korean types sounds, and presses Enter to pick the word. Your
`keydown` handler sees that Enter too.

```js
input.addEventListener("keydown", (e) => {
  if (e.isComposing || e.keyCode === 229) return;   // the input method's key, not ours
  if (e.key === "Enter") send();
});
```

In Edge 159 the Enter that picks a word arrives with `isComposing: true` and `keyCode: 229`. The next one,
which means "send", has `false` and `13`.

* **Return early while a composition is open**, before you look at the key. It holds for Enter, Escape,
  Tab and the arrows, which move in the list of words.
* **Check both properties.** Safari sends the key after the composition has ended, so `isComposing` is
  already false and only the 229 is left. The Radix commit records it.
* **In React, read `event.nativeEvent.isComposing`.** The event that React passes has no such field.
* **Put it in one function**, `isOwnKey(event)`, and use it in every handler on a text field: the search
  box, the tag input, the chat and the dialog that closes on Escape.
* **Prefer a `<form>` with a `submit` handler** to a handler for Enter. The browser then decides.
* **Test it**: dispatch a `KeyboardEvent` with `{ key: "Enter", isComposing: true }` and expect nothing.

Failure-mode check: **if this Enter picks a word in a Japanese keyboard, what does my handler do?**

What a native control already does for you is `[R:a-control-is-a-native-element]`.

## Whatever adds a listener, timer or subscription also removes it, through one AbortSignal [R:a-listener-is-removed-by-its-owner]

> Partly held by lint:relearn/listener-has-an-owner + compiler:TS2554 where the controls pack is installed; a Node `emitter.on` that nobody takes off, and a signal that nobody aborts is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits undici 313f4e01; got 3cc40b5, 602b179; react-router 19e1f0f2; trpc d10c84f7 -- read 2026-12-23, for what was added that day.

A listener is a reference from a long-lived object to your function, and from it to everything the
function uses. A component that listens on `window` and goes away without removing its listener is
still in memory, and still runs.

```js
target.addEventListener("x", () => save());
target.removeEventListener("x", () => save());   // removes nothing: this is another function

const scope = new AbortController();
window.addEventListener("resize", onResize, { signal: scope.signal });
socket.addEventListener("message", onMessage, { signal: scope.signal });
scope.abort();                                    // removes both
```

* **Give each owner one `AbortController`**, and pass its signal to every `addEventListener` and
  `fetch`. Ending the owner is then one call, and a new listener cannot be forgotten.
* **A short task on a long-lived signal removes its listener when it ends**, also when it succeeds. Each
  request otherwise leaves one on the signal of the whole program. undici, got, React Router and tRPC had
  this leak.
* **Node's `emitter.on` ignores a `{ signal }`** and says nothing. `events.on` and `events.once` take one.
* **Where there is no signal, keep the handle**: the same function for `removeEventListener`, the id
  for `clearInterval`, the observer for `disconnect()`.
* **Return the clean-up from the set-up**, as an effect in a UI framework does, so that the two are
  written together.
* **For one event, use `{ once: true }`.**
* **Read Node's `MaxListenersExceededWarning` as a leak**, until shown otherwise. Raising the limit
  hides it.
* **A cache keyed by an object is a `WeakMap`**, or it keeps each key alive.

Failure-mode check, for each `addEventListener`, `.on` and `setInterval`: **which line removes it, and
what makes that line run?**

## A long synchronous task stops every timer, request and click, so split it or move it to a worker [R:a-long-task-blocks-every-other]

One thread runs all of a program's JavaScript. While a function runs, nothing else does: no other
request is answered, no timer fires, no click is handled. A 10 ms timer set before a 300 ms loop
fires at about 300 ms.

* **`async` does not move work off the thread.** An `async` function runs synchronously up to its
  first `await`, and a loop with no `await` in it blocks exactly as before.
* **Awaiting a settled promise is not a pause.** Its continuation runs before timers and I/O, so a
  loop of `await null` still starves them. To let the rest run, yield to a task: `setImmediate` in
  Node, `scheduler.yield()` or `setTimeout` in a browser.
* **Keep `*Sync` calls to start-up and command-line scripts**, never in a handler. `readFileSync` and
  the synchronous crypto and compression calls hold every client for as long as they take.
* **Bound what one call may process.** `JSON.parse`, a sort or a regular expression over input of any
  size is a delay that the sender chooses. Limit the size first
  (`[R:a-regex-can-take-exponential-time]`).
* **Move real computation to a worker**: `worker_threads` in Node, a `Worker` in a browser. Passing
  the data copies it, unless its buffer is transferred, so measure that the move pays.
* **Measure the delay itself**: `monitorEventLoopDelay` from `node:perf_hooks`, or the long-task
  entries of `PerformanceObserver`. Average response time hides it.

`[R:a-coroutine-never-blocks-the-loop]` is the same rule in Python.

Failure-mode check, for each loop and `*Sync` call: **with the largest input allowed, how long does
everyone else wait?**

## A method passed as a value loses its `this`: pass an arrow, or bind it [R:a-method-passed-is-unbound]

> Partly held by lint:@typescript-eslint/unbound-method + compiler:TS2683 where the controls pack is installed; a method seen through an interface that declares it as a property is held by this instruction alone, and without the pack so is the whole rule.

In JavaScript `this` is decided by how a function is called. `obj.method()` passes `obj`;
`const f = obj.method; f()` passes `undefined` in strict-mode code, which every module and class
body is; and an event emitter passes itself. A method reference carries no memory of the object
it came from.

```ts
class Uploader {
  private count = 0;
  onDone() { this.count++; }
}
const u = new Uploader();
queue.on("done", u.onDone);           // this is the emitter: it increments the emitter's count
queue.on("done", () => u.onDone());   // this is u
```

* **Pass an arrow that calls the method**, or `u.onDone.bind(u)`. Where the listener must be
  removed later, keep the bound function: removal needs the same reference.
* **Methods meant to be passed around are arrow-function properties**
  (`onDone = () => { this.count++; };`): bound per instance, at the cost of one function per
  instance instead of one on the prototype.
* **Declare `this` where a function depends on it**: a `this: Uploader` parameter makes the
  checker refuse a call that would bind it wrongly.

`@typescript-eslint/unbound-method` reports a method reference passed where its `this` would be
lost.

Failure-mode check, for every method reference that is not called on the spot: **what will
`this` be when it runs?**

## A JavaScript number is a double: integers above 2^53 lose digits, and parsing a number is explicit [R:a-number-is-not-an-integer]

> Partly held by lint:relearn/text-to-number + lint:no-restricted-properties + type:TS2345 where the controls pack is installed; a database driver that answers a rounded number, and a sum that grows past 2^53 is held by this instruction alone, and without the pack so is the whole rule.

Every `number` is an IEEE 754 double. Integers are exact up to `Number.MAX_SAFE_INTEGER`
(2^53 − 1); above that, not every integer is representable and the value rounds silently.

```ts
JSON.parse('{"id": 9007199254740993}').id   // 9007199254740992: a different ID
```

* **64-bit integers from outside are strings or `bigint`.** Ask the API or driver for string
  IDs (most can emit them), keep identifiers as branded strings
  (`[R:brand-a-domain-identifier]`), and use `bigint` where arithmetic on large integers is
  genuine.
* **Where the sender will not change, read the digits.** The function you pass to `JSON.parse` gets the
  original text as `context.source`, and `JSON.rawJSON` writes it back. It works in Node 24:
  `JSON.parse(s, (k, v, c) => (k === "id" ? c.source : v))`. A plain `JSON.parse` has already rounded.
* **Money is never a `number`**: `[R:money-is-not-a-float]` holds here with no exception —
  integer minor units within the safe range, or a decimal library.
* **Strings become numbers through one function that refuses garbage.** `Number("")` and
  `Number(" ")` are `0`, `parseInt("12px")` is `12`, and `parseInt` without a radix guesses.
  Check `Number.isFinite` or `Number.isSafeInteger` on the result and refuse otherwise, or let
  the schema at the boundary do it (`[R:a-response-is-unknown-until-parsed]`).
* **NaN is not an error.** It is unequal to everything, itself included, and arithmetic on it
  yields `NaN` silently; test with `Number.isNaN`, never `=== NaN`.
* **Division and remainder are not integer operations**: `7 / 2` is `3.5`, and `%` keeps the
  sign of the dividend. Use `Math.trunc` or `Math.floor` deliberately.

Failure-mode check, for every numeric value: **can it exceed 2^53, and if it arrived as text,
what did the parse refuse?**

## A regular expression applied to outside input can take exponential time, so bound the input and keep the pattern simple [R:a-regex-can-take-exponential-time]

> Partly held by lint:redos/no-vulnerable + lint:relearn/pattern-from-text where the controls pack is installed; the length limit on outside text, and a pattern inside a package is held by this instruction alone, and without the pack so is the whole rule.

The engine backtracks: when a match fails, it tries every other way to divide the text. Where one
repetition sits inside another over the same characters, the number of ways doubles with each
character.

```js
/^(a+)+$/.test("a".repeat(28) + "!")   // 1.4 s on one machine, and each further "a" about doubles it
```

Nothing can interrupt it, and it holds the only thread (`[R:a-long-task-blocks-every-other]`), so one
request stops the server.

* **Limit the length first**, before the pattern runs, to what the field can really hold.
* **Avoid a repetition inside a repetition**, and neighbours that match the same characters:
  `(\w+\s?)*`, `(a|a)*`, `.*.*`. Write the pattern so that each character can be consumed in only one
  way.
* **Anchor it** with `^` and `$`. An unanchored pattern is tried again from every position.
* **Prefer a parser or plain string methods** for structured text: `new URL(s)`, `split`,
  `startsWith`. An address is checked by sending mail to it, not by a page of pattern.
* **Escape text that becomes part of a pattern** with `RegExp.escape(s)` where the runtime has it, as
  Node 24 does. Never accept a whole pattern from a user, unless a linear-time engine such as RE2
  runs it.
* **Lint the patterns, and let a check that gives up fail.** `redos/no-vulnerable` in ESLint passes a
  pattern when its own check fails or times out, unless `ignoreErrors` is `false`.
* **Test the near miss.** A pattern is fast on what it accepts. The slow case is a long input that
  fails at its last character.

Failure-mode check, for each pattern that meets outside text: **how long does it take on the longest
input allowed, when the last character is wrong?**

## length, slice and indexing count UTF-16 code units, not characters [R:a-string-is-counted-in-code-units]

| Text | `length` | Code points, `[...s].length` | Seen by a person |
|---|---|---|---|
| `é` as one character | 1 | 1 | 1 |
| `é` as `e` and an accent | 2 | 2 | 1 |
| 😀 | 2 | 1 | 1 |
| 👨‍👩‍👧 | 8 | 5 | 1 |

* **Cut text between segments**, with `Intl.Segmenter`. `"😀".slice(0, 1)` is half a character, which
  becomes `�` when it is encoded.
* **Say what a limit counts.** A database column may count bytes or code points. Measure bytes with
  `new TextEncoder().encode(s).length`, and use the same unit on both sides.
* **Normalise before comparing or storing a key**: `s.normalize("NFC")`. The two spellings of `é` are
  otherwise two names.
* **Compare for people with `Intl.Collator`**, and not with `toLowerCase()`, which depends on the
  language for some letters (`[R:sort-takes-a-comparator]`).
* **Decode a stream with one decoder**: `TextDecoder` with `{ stream: true }`, or
  `setEncoding("utf8")` in Node. Decoding each chunk alone breaks a character that spans two.

Failure-mode check, for each `length` and `slice` on text: **what does it do to 👨‍👩‍👧, and who else
counts the same limit?**

## Walk an array with for...of, never for...in, and never leave holes in one [R:an-array-is-walked-with-for-of]

> Partly held by lint:no-restricted-syntax + lint:@typescript-eslint/no-array-delete + lint:unicorn/no-new-array where the controls pack is installed; adding or removing while walking, and a hole made by writing past the end is held by this instruction alone, and without the pack so is the whole rule.

```js
for (const i in [7, 8]) i + 1;             // "01", "11": the keys are strings
new Array(3).map(() => 1);                 // three holes: the callback never ran
Array.from({ length: 3 }, () => 1);        // [1, 1, 1]
delete xs[1];                              // leaves a hole; the length is unchanged
```

* **`for (const x of xs)`** for the values, and `xs.entries()` where the index is needed too. It also
  works on a `Map`, a `Set`, a string and a generator, and it allows `await`, `break` and `return`.
* **`Object.entries(o)` for an object's own keys.** `for...in` also walks what it inherits.
* **Remove with `filter` or `toSpliced`**, and not with `delete`.
* **`new Array(n).fill([])` puts one array in every slot.** Use `Array.from` with a function when each
  needs its own.
* **Do not add or remove while walking.** `splice` inside the loop skips the next element. Build a new
  array instead.
* **An index out of range is not an error**: `xs[xs.length]` is `undefined`, and the fault shows up
  somewhere else. Use `xs.at(-1)` for the last one, and check for an empty array.

ESLint's `no-restricted-syntax` can refuse `ForInStatement`, and `no-sparse-arrays` refuses a hole in a
literal.

Failure-mode check, for each loop: **are these keys or values, and what happens with an empty array?**

## An error event with no listener is thrown and ends the process, and a try around pipe does not catch it [R:an-error-event-needs-a-listener]

> Partly held by lint:relearn/emitter-has-error-listener + pack-test:lib/owned.ts where the controls pack is installed; an emitter that is returned at once, or made by a function of a package is held by this instruction alone, and without the pack so is the whole rule.

Node's emitters report failure as an event. With nobody listening for `error`, the event is thrown, and
by then the `try` that started the work has ended.

```js
try { createReadStream(path).pipe(res); } catch { /* never runs for a missing file */ }

import { pipeline } from "node:stream/promises";
await pipeline(createReadStream(path), createGzip(), res);   // rejects, and closes all three
```

* **Join streams with `pipeline`**, never `.pipe()`. `.pipe()` passes data on and not errors, and it
  leaves the other streams open when one fails.
* **Give every long-lived emitter an `error` listener** where it is created: server, socket, database
  client, child process, worker.
* **A child process fails in two ways**: `error` when it could not start, and a non-zero code in
  `close` when it did. Handle both.
* **Do not carry on after `uncaughtException`.** Use it to log and exit, and let a supervisor restart
  the process, because its state is unknown.
* **Respect the pressure**: `write()` returning `false` asks you to wait for `drain`, and `pipeline`
  does it for you.

A rejected promise has the same fate (`[R:every-promise-is-awaited-or-handled]`).

Failure-mode check, for each emitter created: **if it fails one second from now, which line runs?**

## Modules that import each other see unfinished exports, so break the cycle [R:an-import-cycle-reads-a-name-too-early]

> Partly held by lint:import-x/no-cycle + lint:@typescript-eslint/no-require-imports where the controls pack is installed; work done when a module loads, and every cycle in a CommonJS project is held by this instruction alone, and without the pack so is the whole rule.

Modules run in order, once each. In a cycle, one of them must run before what it imports is ready.

| | A constant or class used at load time | A function declaration |
|---|---|---|
| ES modules | throws a `ReferenceError` | works, because it is hoisted |
| CommonJS | `undefined`, so `LIMIT + 1` is `NaN` | `undefined`, if not yet exported |

It works from one entry point and fails from another, so a passing test proves only its own order.

* **Move what both need into a third module** that imports neither. A cycle nearly always means that
  one file holds two things.
* **Import from the file that defines a name**, not from its own folder's `index.js`. Those index files
  are the usual source of cycles that nobody wrote.
* **Do nothing at load time but define.** Reading configuration, opening a connection or registering a
  handler goes into a function that `main` calls, and the order is then written down.
* **Check for cycles in the gate**: `import-x/no-cycle` in ESLint, or `madge --circular`. For `.ts` files
  the lint reports nothing until `import-x/extensions` lists `.ts`, and an import written as `./b` or
  `./b.js` needs a resolver too. Make a cycle on purpose and see it reported.
* **Read Node's warning** about a "non-existent property … inside circular dependency" as an error.

Failure-mode check, for each import: **does anything this file loads import this file again, and do I
use the name before both have finished?**

## An install runs other people's code, so install from the lockfile and choose which scripts may run [R:an-install-runs-other-peoples-code]

> Partly held by pack-test:.npmrc + pack-detector:ci-install + pack-detector:npx-fetches where the controls pack is installed; a package that acts when it is imported, and an install in a script that CI calls is held by this instruction alone, and without the pack so is the whole rule.

A dependency's install script runs as you, before you have used a line of it, and so does each of its
own dependencies.

* **CI and production run `npm ci`.** It installs exactly the lockfile and fails if `package.json`
  disagrees. Commit the lockfile, and read its diff: a one-line change can bring fifty packages.
* **Turn install scripts off** with `ignore-scripts=true` in the project's `.npmrc`, and rebuild by name
  the few that need theirs. It also stops your own `pre` and `post` scripts, so call those openly. npm 12
  blocks the scripts of dependencies by itself. npm 11 only warns, and with `strict-allow-scripts=true` it
  refuses. Both read the list `allowScripts` in `package.json`.
* **`npx NAME` fetches from the registry whatever has that name.** With TypeScript missing, `npx tsc`
  offers an old package called `tsc`, not the one you use. Install the tool as a dev dependency and use
  `npx --no-install`.
* **Check the name before adding it.** A package that an assistant suggests may not exist, or someone
  may have registered the name because assistants suggest it. Open its page and repository first.
* **Give the install step no secrets.** A publishing token or cloud key belongs only to the step that
  uses it (`[R:a-grant-is-derived-from-use]`).
* **Wait some days before taking a new release.** Most hijacked versions are found and removed quickly.
  `min-release-age=7` in `.npmrc` makes npm choose only versions that are at least seven days old.
* **Price it first** (`[R:price-every-dependency]`): the runtime already has `fetch`, `crypto.randomUUID`,
  `structuredClone`, a test runner and argument parsing.

Failure-mode check, for each line of the lockfile's diff: **who published this, and what did it run on
this machine?**

## Every promise is awaited, returned or explicitly handled, and an async callback is never given to code that ignores it [R:every-promise-is-awaited-or-handled]

> Partly held by lint:@typescript-eslint/no-floating-promises + lint:@typescript-eslint/no-misused-promises + lint:@typescript-eslint/return-await where the controls pack is installed; a promise kept in a variable and forgotten, and an async function set as `button.onclick` is held by this instruction alone, and without the pack so is the whole rule.

A promise nobody awaits is work nobody waits for and a failure nobody hears. Node terminates
the process on an unhandled rejection by default (since version 15); a browser logs it and
carries on. Neither is a decision the code made.

```ts
items.forEach(async (i) => { await save(i); });   // forEach ignores the promises: returns at once
await Promise.all(items.map((i) => save(i)));     // waits for all; the first rejection rejects

try { save(item); } catch { /* never runs: the rejection happens later */ }
```

* **`await` it, `return` it, or end it in a `.catch` that handles the error.** A deliberate
  fire-and-forget is written `void work().catch(report)`, so the decision and the error path
  are both on the page.
* **`forEach` and most event APIs ignore a returned promise.** Use `for … of` with `await` for
  sequential work, `Promise.all` over `map` for concurrent work, and `Promise.allSettled` when
  every outcome is wanted — its results are values to check, not exceptions.
* **A test awaits its assertion.** Since version 5, `fc.assert` of fast-check always returns a promise. A
  test of a false law that did not await it was shown as passed.
* **Bound the concurrency.** `Promise.all` over ten thousand items starts ten thousand requests
  at once; use a limiter (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`).
* **Cancellation is passed, not implied**: an `AbortSignal` threaded through to `fetch` and
  timers, because a promise cannot be cancelled from outside.

The type-aware lints hold this exactly: `@typescript-eslint/no-floating-promises` (a promise
left unhandled in a statement) and `no-misused-promises` (a promise-returning function where a
void callback or a condition is expected). Turn both on, and fail the gate on them.

Failure-mode check, for every call that returns a promise: **who waits for this, and where does
its rejection go?**

## JSON.stringify silently drops or changes what JSON cannot hold, so convert on purpose [R:json-drops-what-it-cannot-say]

> Partly held by type:TS2322 + lint:no-restricted-properties + pack-property:what-was-sent-comes-back where the controls pack is installed; a logger or another library that calls `JSON.stringify` for you is held by this instruction alone, and without the pack so is the whole rule.

| Value | After `JSON.stringify` |
|---|---|
| `undefined` or a function, in an object | the key is gone |
| the same, in an array | `null` |
| `NaN`, `Infinity` | `null` |
| `Map`, `Set`, `Error` | `{}` |
| `Date` | a string, and it stays one after `JSON.parse` |
| `BigInt`, or a cycle | throws a `TypeError` |

Only the last row says that anything is wrong. An error logged as `{}` is the most common loss.

* **Convert at the edge, by name**: `[...map]`, `date.toISOString()`, `String(id)`. The other side
  parses it back (`[R:a-response-is-unknown-until-parsed]`).
* **Log an error by its fields**: `{ name, message, stack, cause }`, or a logger that knows errors.
* **Send `null` where absence has a meaning.** `{ email: undefined }` arrives as no key, which an
  update may read as "leave it".
* **Copy with `structuredClone`**, which keeps a `Date`, a `Map`, a `Set` and cycles, and throws on a
  function.
* **Never hash or compare JSON text** unless the keys are in a fixed order. Two equal objects can
  differ in it.

Failure-mode check, for each `JSON.stringify`: **what comes back from `JSON.parse`, for every type of
field in it?**

## Default with `??` and compare with `===`: falsy is not the same as absent [R:nullish-is-not-falsy]

> Partly held by lint:@typescript-eslint/prefer-nullish-coalescing + lint:@typescript-eslint/strict-boolean-expressions + lint:eqeqeq where the controls pack is installed; one absent value in the codebase, and a `?.` that hides a missing value is held by this instruction alone, and without the pack so is the whole rule.

`||` falls back on any falsy value: `0`, `NaN`, `""`, `false`, `null`, `undefined`. `??` falls
back only on `null` and `undefined`. The first is right when emptiness is the question, and
wrong for "was it supplied", which is the more common one.

```ts
const retries = opts.retries || 3;   // retries: 0 becomes 3
const retries = opts.retries ?? 3;   // 0 stays 0
```

* **Defaults use `??`, and `??=` to assign.** `@typescript-eslint/prefer-nullish-coalescing`
  finds the `||` that should be `??`.
* **Comparisons use `===` and `!==`** (`eqeqeq`). `==` applies abstract equality —
  `"" == 0`, `"0" == 0` and `[] == false` are all true — so the result depends on both
  operands' runtime types.
* **Conditions test what they mean**: `items.length === 0`, `name !== undefined`, `count > 0`,
  not `!items.length` or `if (name)`. `@typescript-eslint/strict-boolean-expressions` refuses a
  non-boolean condition and forces the explicit test.
* **One absent value per codebase.** Optional properties are `undefined`; `null` only where an
  external API returns it, converted at the boundary. Two representations of nothing means
  every check must test both (`[R:no-sentinel-values]`).
* **Optional chaining accepts absence at every step.** `a?.b?.c` yields `undefined` quietly
  when `a` is missing; where a missing `a` is a bug, that hides it. Use `?.` where absence is
  expected, not to quiet the checker.

`[R:truthiness-is-not-presence]` is the same hazard in Python.

Failure-mode check: **can this value legitimately be 0, "" or false — and if it is, which branch
runs?**

## Plain JavaScript can still be checked: turn on checkJs and write the types in JSDoc [R:plain-javascript-can-be-type-checked]

> Partly held by compiler:TS2551 + compiler:TS2345 + compiler:TS7006 where the controls pack is installed; whether the gate runs `tsc`, and a value that a package types as `any` is held by this instruction alone, and without the pack so is the whole rule.

```js
// @ts-check
/** @param {number} n */
export function twice(n) { return n * 2; }

twice("4");                                 // error: string is not assignable to number
const o = { retries: 1 };  o.retires = 2;   // error: property 'retires' does not exist
```

Without the first line, both run, and the second quietly adds a property.

* **Start with `// @ts-check`** in the files that matter most, then set `allowJs`, `checkJs` and
  `noEmit` in a `tsconfig.json` for the rest. The code that ships does not change.
* **Run it in the gate** as `tsc --noEmit`, not only in an editor
  (`[R:a-bundler-strips-types-it-never-checks]`).
* **Write types where values cross**: exported functions and what enters from outside. Inference does
  the rest.
* **Share a type** with `@typedef`, or import one: `/** @import { Order } from "./types.js" */`.
* **Lint as well.** ESLint's recommended set finds what types do not: a variable that nothing reads, a `case` that
  falls through, a condition that is always true.
* **For a new program of any size, propose TypeScript.** Choose JSDoc where a build step is not
  wanted: a script, a small library, a page with no bundler.

Failure-mode check: **if I misspell a property name now, which command fails?**

## `readonly` and `as const` are compile-time and shallow: share data immutably, and copy deliberately [R:readonly-is-a-compile-time-promise]

> Partly held by lint:relearn/shared-after-copy + lint:no-param-reassign + type:TS2540 where the controls pack is installed; a shallow copy that another function changes, and a second reference that is not read-only is held by this instruction alone, and without the pack so is the whole rule.

JavaScript passes objects by reference, and every cheap copy it makes is one level deep.
TypeScript's immutability markers are checks on one reference's view of a value — erased at
runtime, and shallow at compile time.

```ts
const config: Readonly<Config> = load();
config.limits.max = 99;          // compiles: Readonly is shallow
const next = { ...state };
next.items.push(item);           // mutates state.items as well
```

* **Do not mutate parameters.** Return a new value: `[...xs, x]`, `xs.toSorted()`,
  `xs.toSpliced()`, `{ ...o, field }`. The in-place methods — `sort`, `reverse`, `splice`,
  `push` — change the caller's array. Typing a parameter `readonly T[]` makes the checker
  refuse them.
* **Deep immutability is declared deeply**: a `DeepReadonly<T>` type, `as const` on literals
  (deep for the literal), and `Object.freeze` only where runtime enforcement is wanted —
  knowing `freeze` is shallow too.
* **An independent copy says how deep.** `structuredClone(x)` copies nested data, though not
  functions or class prototypes; a spread copies one level. For state updates, copy along the
  path that changes and share the rest.
* **`readonly` does not survive an alias.** A `readonly T[]` can be assigned from a `T[]` that
  someone else still mutates; the promise is about this reference, not the object.

`[R:a-copy-is-one-level-deep]` is the same discipline in Python.

Failure-mode check, for every object that crosses a function boundary: **if anything mutates a
nested value through either reference, who else sees it?**

## `sort` compares as strings unless given a comparator, and it reorders in place [R:sort-takes-a-comparator]

> Partly held by lint:@typescript-eslint/require-array-sort-compare + lint:unicorn/no-array-sort + compiler:TS2345 where the controls pack is installed; text for people sorted by code unit, and a comparator that contradicts itself is held by this instruction alone, and without the pack so is the whole rule.

The default comparator converts elements to strings and compares them by UTF-16 code units. For
plain ASCII strings that is roughly alphabetical; for everything else it is wrong in a way that
looks almost right.

```ts
[10, 9, 1].sort()                              // [1, 10, 9]
[10, 9, 1].toSorted((a, b) => a - b)           // [1, 9, 10]; the original is untouched
names.toSorted((a, b) => a.localeCompare(b))   // human order, locale-aware
```

* **Always pass a comparator.** Numbers: `(a, b) => a - b` (for finite numbers; compare bigints
  with `<`). Strings shown to people: `localeCompare` or a shared `Intl.Collator`. Dates: compare
  `getTime()`. Records: compare a key, and break ties explicitly so the order is total.
* **`toSorted` (ES2023) returns a new array**; `sort` reorders the one it was given, which the
  caller may still be using (`[R:readonly-is-a-compile-time-promise]`).
* **A comparator returns negative, zero or positive, consistently.** One returning a boolean,
  `(a, b) => a > b`, is not a comparator, and engines may produce any order from it.
* **Order by an explicit rank** where order carries meaning — severity, priority — never by the
  incidental string form of a value (`[R:order-by-explicit-rank]`).

`@typescript-eslint/require-array-sort-compare` refuses `sort()` and `toSorted()` without a
comparator.

Failure-mode check, for every sort: **what does this compare — and for numbers, negative values
or accented names, is that the order I meant?**

## What was read before an await may have changed after it, so read again, or make the change in one step [R:state-read-before-an-await-is-stale-after-it]

> Partly held by lint:relearn/shared-state-in-async + lint:require-atomic-updates + type:TS2322 where the controls pack is installed; a decision made before the await, a field written after it, and two processes is held by this instruction alone, and without the pack so is the whole rule.

One thread means that no other code runs *between* awaits. At each `await`, any other handler may run
to its own next one.

```js
async function pay(n) {
  const b = balance;        // both calls read 100
  await audit(n);
  balance = b - n;          // the last to finish wins: 50, not 20
}
```

* **Read, decide and write with no `await` between them.** `balance -= n` after the `await` is right.
  `balance = balance - await cost()` is not: the left operand is read before the wait. Nor is
  `balance -= await cost()`, for the same reason. ESLint's `require-atomic-updates` reports both.
* **Only the latest request may update the screen.** A search box that sends one request for each key
  shows whichever answer comes last. Abort the previous request, or compare a sequence number before
  using the answer.
* **Store the promise, not the result, when filling a cache.** Between the miss and the answer, every
  other caller also misses.

```js
let config;
const getConfig = () => (config ??= load().catch((e) => { config = undefined; throw e; }));
```

* **Put a lock where a sequence must not overlap**, a small promise queue for example. Keep it narrow.
* **Memory is not the only state.** Two server processes share a database and not a variable, so the
  check belongs in the write (`[R:a-read-then-write-is-one-transaction]`).

Failure-mode check, for each `await`: **which values read above it are used below it, and who could
have changed them?**

## Text enters a page through textContent, never through innerHTML [R:text-never-becomes-html]

> Partly held by lint:no-unsanitized/property + lint:no-unsanitized/method + lint:relearn/address-is-safe where the controls pack is installed; raw HTML in Vue and Svelte templates, and HTML joined on a server is held by this instruction alone, and without the pack so is the whole rule.

Markup parsed from a string cannot tell your tags from the user's. A script in a page acts as the
person who is signed in.

```js
row.innerHTML = `<td>${user.name}</td>`;   // the name <img src=x onerror=steal()> runs

const cell = document.createElement("td");
cell.textContent = user.name;               // always text
row.append(cell);
```

* **Use `textContent`, or the framework's ordinary interpolation**, which does the same.
* **Search for the ways around it**: `innerHTML`, `outerHTML`, `insertAdjacentHTML`,
  `dangerouslySetInnerHTML`, `v-html`, `{@html}`. Each use needs a reason beside it.
* **Where rich text is the feature, sanitise it** with a maintained library such as DOMPurify, at the
  point where it is inserted, and never with a regular expression.
* **An address is code too.** A `javascript:` link runs when clicked. Parse with `new URL` and allow
  only `https:`, `http:` and `mailto:`.
* **JSON inside a `<script>` element ends at `</script>`**, wherever it occurs in the data. Escape `<`
  as `\u003c`.
* **Add a Content Security Policy** that refuses inline script. It is the second barrier, for the use
  that was missed.
* **Better, let the browser refuse the string.** With the policy `require-trusted-types-for 'script'`,
  `innerHTML`, `insertAdjacentHTML` and `document.write` throw a `TypeError` when they are given text.
* **Check a message's sender.** A `message` handler compares `event.origin` with the one it expects
  before reading the data.

It is `[R:a-value-is-bound-never-spliced]` for a page instead of a query.

Failure-mode check, for each place that text reaches the page: **what happens if it is
`<img src=x onerror=alert(1)>`?**

## Declare the byte order of each field from the wire or the disk [R:a-field-from-the-wire-declares-its-byte-order]

> Written down from Commits ovpn-dco 3e9e3ef, fd3dac4; drbd 47916511; linux-apfs-rw a7bfd1c; linux-exfat-oot 01a7b8c; drbd 1dff27a5, 08d8689c, 886336dc; zfs 9f3950433, diffs read -- read 2026-12-23.

A plain `u32` does not say in which order its bytes are. x86 and most arm64 machines are little-endian, so two
of them agree with each other and are both wrong.

```c
struct hdr_plain { u32    len; };
struct hdr_wire  { __le32 len; };

u32 plain_len(const struct hdr_plain *h) { return h->len; }               /* silent */
u32 wire_len(const struct hdr_wire *h)   { return h->len; }               /* the same mistake */
u32 wire_ok(const struct hdr_wire *h)    { return le32_to_cpu(h->len); }
```

```text
sparse:  wire.c: warning: incorrect type in return expression (different base types)
         wire.c:    expected unsigned int
         wire.c:    got restricted __le32 const [usertype] len
gcc:     nothing about any of the three
```

The bytes `00 00 01 02` are 258 in network order, and 33619968 as a plain `u32` on x86.

* **Use `__be32` or `__le32` in every structure that is sent or stored.** Keep `u32` for memory.
* **Run sparse in CI**, with `make C=2`, and let a new endian warning fail the build. Without it the types say
  nothing.
* **Convert once, at the edge**, and give the converted value another name.
* **Read a netlink attribute with the getter of its own width.** ovpn-dco mixed `u8` and `u16`, and the number
  was wrong only on big-endian machines.
* **Use `get_unaligned_be32` for a field at any address.**
* **Test with bytes that you wrote out by hand**, and not with a header made by the same code. A run on a
  big-endian machine is better still. That was not done here.

Failure-mode check: **which tool would complain if this field were used without its conversion?**

The layout of such a structure in Rust is `[R:a-foreign-type-states-its-layout]`.

## Declare the module's real licence, and check which of the symbols it calls are GPL-only, before choosing that licence [R:a-gpl-only-symbol-needs-a-gpl-module]

> Written down from Linux Documentation/admin-guide/tainted-kernels.rst at docs.kernel.org, and Module.symvers in Ubuntu linux-headers-6.8.0-155-generic -- read, and the builds below run with gcc 13.3.0 and GNU make 4.3 under WSL, nothing loaded, 2026-12-21.

The licence is part of the build, not a comment. modpost compares it with the export type of every
symbol the module calls, and stops.

```text
$ grep -P '\tdebugfs_create_dir\t' Module.symvers
0x9cecfd19      debugfs_create_dir      vmlinux EXPORT_SYMBOL_GPL
$ make -C linux-headers-6.8.0-155-generic M=$PWD modules
ERROR: modpost: GPL-incompatible module gplsym.ko uses GPL-only symbol 'debugfs_remove'
ERROR: modpost: GPL-incompatible module gplsym.ko uses GPL-only symbol 'debugfs_create_dir'
```

* **Write `MODULE_LICENSE` with the licence the code is really under.** Without it the build
  stops: "missing MODULE_LICENSE()".
* **Check every symbol you call in the target's `Module.symvers`** before deciding the licence.
  The fourth column says `EXPORT_SYMBOL` or `EXPORT_SYMBOL_GPL`.
* **Recheck on each kernel release.** An export can change from `EXPORT_SYMBOL` to
  `EXPORT_SYMBOL_GPL`, or be removed (`[R:an-in-kernel-api-is-checked-per-release]`).
* **Never declare "GPL" for code that is not under it**, and never look a symbol up by address
  to get around an export. Both put the licence question in front of a lawyer, not a compiler.
* **Export your own symbols with `EXPORT_SYMBOL_GPL`**, and add a namespace with
  `EXPORT_SYMBOL_NS_GPL` when only your own modules call them.
* **Expect a taint flag** when a module with a non-GPL licence loads. The flag, `P`, goes into
  every oops report. The kernel's documentation warns that developers often ignore reports from a
  tainted kernel.

Failure-mode check, for each call into the kernel: **how is this symbol exported in the target tree, and does the module's licence permit it?**

## Keep a large structure off the kernel stack [R:a-large-local-does-not-fit-the-kernel-stack]

> Written down from Commits lustre 8e9abba63; drbd 5b277b60; lttng-modules 9005f76; wireguard-linux-compat 72d89c6, diffs read -- read 2026-12-23.

On x86-64 a kernel thread has 16 KB of stack for the whole chain: the system call, the file system, the block
layer and your function. It does not grow.

```c
struct cfg { char name[64]; u32 nid[600]; };

static int __init st_init(void) { struct cfg c; return fill(&c); }
```

```text
st.c:5:66: warning: the frame size of 2656 bytes is larger than 2048 bytes [-Wframe-larger-than=]
```

* **Allocate it with `kmalloc`**, and free it on every way out. `__free(kfree)` does that from 6.5.
* **Set a limit of your own in the module's Makefile, and fail on it**: `-Werror=frame-larger-than=1024`. The
  tree's limit is `CONFIG_FRAME_WARN`, which was 2048 here and 1024 where Lustre and LTTng met it.
* **Build for a 32-bit kernel and with clang too.** DRBD's descriptor passed the limit there, with KASAN.
* **Split a large `switch`.** The locals of its cases can add up in one frame. The ioctl function of LTTng had
  1032 bytes.
* **Do not raise the limit to make the warning go.** WireGuard had set it to 8192, and later removed that line
  and made the frames smaller.
* **Do not recurse over input.** The compiler measures one frame and not the chain.

Failure-mode check: **how many bytes does this function add, and who is already on the stack when it runs?**

Checking the size of the allocation that replaces it is
`[R:an-allocation-from-a-count-uses-the-checked-helpers]`. A limit for nested input is
`[R:nested-input-has-a-depth-limit]`.

## Rate-limit every kernel message on a path that runs per packet, per interrupt or per request [R:a-message-on-a-hot-path-is-rate-limited]

> Written down from Linux Documentation/core-api/printk-basics.rst at docs.kernel.org; include/linux/ratelimit_types.h in Ubuntu linux-headers-6.8.0-155-generic; /proc/sys/kernel/printk_ratelimit on WSL 6.6.114.1 -- read 2026-12-21; no flood was reproduced; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21.

A message is cheap until the condition that prints it happens at event rate. Then it fills the log,
and a legacy console flushes it synchronously on the CPU that printed.

```c
static irqreturn_t demo_irq(int irq, void *data)
{
	if (unlikely(!demo_ready(data))) {
		dev_err_ratelimited(dev, "irq before ready\n");   /* 10 per 5 s here */
		return IRQ_NONE;
	}
	/* the handler's work */
	return IRQ_HANDLED;
}
```

* **Use `pr_*_ratelimited` or `dev_*_ratelimited`** for any message on a per-event path. Each
  call site has its own limit: 10 messages every 5 seconds by default in 6.8.
* **Use `pr_*_once` or `dev_*_once`** for a condition that needs to be reported once per boot.
* **Use `pr_debug` or `dev_dbg` for tracing**, which compiles to nothing, or with
  `CONFIG_DYNAMIC_DEBUG` to a site switched off until someone enables it.
* **Count, and report the count.** A statistic in debugfs or a counter says how often it
  happened. A rate-limited log says only that it did.
* **Use a trace event for permanent output on a hot path**, as printk-basics.rst recommends.
  `trace_printk` is for temporary debugging, and the same page says it must not appear in
  mainline code.
* **Print a kernel address with `%p`**, which is hashed. `%px` prints it raw and hands an attacker
  the layout that KASLR hides.

Failure-mode check, for each message: **if the condition that prints this held on every event, how many lines a second would it write, and on which CPU?**

The userspace form of a log write on a bounded path is `[R:no-syscall-on-a-bounded-path]`.

## Build a module with the Kbuild tree of the exact kernel it will load into [R:a-module-is-built-by-its-target-kernels-tree]

> Written down from Linux Documentation/kbuild/modules.rst (Building External Modules) at docs.kernel.org; Ubuntu linux-headers-6.8.0-155-generic .config -- read, and the builds below run on Ubuntu 24.04 under WSL with gcc 13.3.0 and GNU make 4.3, nothing loaded, 2026-12-21.

A module carries the identity of the tree that built it. The build succeeds against any tree. The
mismatch shows only when the module is loaded into another kernel.

```text
$ uname -r
6.6.114.1-microsoft-standard-WSL2
$ make -C /lib/modules/$(uname -r)/build M=$PWD modules
make: *** /lib/modules/6.6.114.1-microsoft-standard-WSL2/build: No such file or directory.
$ make -C /usr/src/linux-headers-6.8.0-155-generic M=$PWD modules     # exit 0
$ modinfo hello.ko | grep vermagic
vermagic:       6.8.0-155-generic SMP preempt mod_unload modversions
```

* **Build with `make -C <tree> M=$PWD`**, and a `Kbuild` file holding `obj-m := name.o`. Kbuild
  supplies the flags, the configuration and the symbol versions. A hand-written `gcc` line has
  none of them.
* **Name the tree of the kernel that loads the module.** For the running kernel it is
  `/lib/modules/$(uname -r)/build`. For any other, pass its path in `KDIR`, and fail the build
  when that path is missing.
* **Compare `modinfo` vermagic with the target's `uname -r`** before shipping. A different string
  is a module for a different kernel.
* **Rebuild on every kernel update.** Register the module with DKMS, or with your distribution's
  equivalent, so that the module is rebuilt when a new kernel is installed.
* **Use the compiler the kernel was built with.** Kbuild warns "the compiler differs from the one
  used to build the kernel": the warning is a version mismatch, and plugins and flags can depend
  on the version.
* **Write a Rust module only for a kernel with `CONFIG_RUST`**, using the `rustc` that its
  `CONFIG_RUSTC_VERSION_TEXT` records. Ubuntu's 6.8.0-155 records rustc 1.75.0 and bindgen
  0.65.1. The WSL 6.6.114.1 kernel has no Rust support at all. Not run: no Rust module was built.

Failure-mode check: **which kernel's tree produced this `.ko`, and is that the kernel that loads it?**

Testing the build on the kernel that runs it is `[R:verify-through-production-path]`.

## Sign a module with a key the target kernel trusts, and test the load where signatures are enforced [R:a-module-is-signed-for-the-kernel-that-enforces-it]

> Written down from Linux Documentation/admin-guide/module-signing.rst and Documentation/admin-guide/tainted-kernels.rst at docs.kernel.org; kernel/module/signing.c at torvalds/linux tag v6.8; the .config of Ubuntu linux-headers-6.8.0-155-generic; /proc/config.gz of WSL 6.6.114.1 -- read, and modinfo run on a module built against the 6.8 headers, 2026-12-21; nothing was signed or loaded; stripping run 2026-12-23 on Ubuntu 7.0.0-56 in a virtual machine, with and without enforcement.

Whether an unsigned module loads is decided by the target machine, not by the build. A test on a
kernel that never checks signatures says nothing about one that does.

```text
WSL 6.6.114.1:        # CONFIG_MODULE_SIG is not set           never checks
Ubuntu 6.8.0-155:     CONFIG_MODULE_SIG=y                       checks
                      # CONFIG_MODULE_SIG_FORCE is not set      refuses only in lockdown
$ modinfo hello.ko    # built against the 6.8 headers: no signer, no sig_key fields
```

* **Find out whether the target enforces signatures** before the first build: its
  `CONFIG_MODULE_SIG_FORCE` or `module.sig_enforce`, whether it boots with Secure Boot, and its
  lockdown state in `/sys/kernel/security/lockdown`.
* **Sign with `scripts/sign-file`** from the target's tree: hash, private key, certificate, module.
  Ship the certificate to the target through MOK enrolment or the kernel's built-in keyring.
* **Let DKMS sign on rebuild**, with a key enrolled once per machine. A module rebuilt for a new
  kernel needs a new signature.
* **Sign after stripping, never before.** The signature is appended outside the ELF container. `strip` and
  a plain `objcopy in.ko out.ko` leave it out, exit 0 and say nothing. Ubuntu's signed `dummy.ko` loaded
  with `module.sig_enforce=1`. After `strip --strip-debug` the load gave "Key was rejected by service", and
  without enforcement it loaded and set the taint flag `E`.
* **Look at the file that you ship**: `modinfo -F signer x.ko` prints nothing when the signature has gone.
* **Keep the private key off the build machines that do not need it.** Anyone with the key can
  load code into every kernel that trusts it.
* **Test one load on a machine that enforces**, with the shipped artefact. A permissive kernel
  loads an unsigned module and only marks it with the taint flag `E`.

Failure-mode check: **on the machine this module ships to, what refuses it, and has this exact file been loaded there?**

Testing through the target's own load path is `[R:verify-through-production-path]`.

## Test a module on a kernel built with lockdep, the atomic-sleep check and KASAN, because a distribution kernel has none of them [R:a-module-is-tested-on-a-debug-kernel]

> Written down from Linux Documentation/dev-tools/kunit/start.rst at docs.kernel.org; lib/Kconfig.debug and the .config of Ubuntu linux-headers-6.8.0-155-generic; /proc/config.gz of WSL 6.6.114.1-microsoft-standard-WSL2 -- read 2026-12-21; run 2026-12-23 on a 7.0.14 kernel built with these options and on Ubuntu 7.0.0-56, in virtual machines: the first reported each mistake, the second none; KUnit run the same day on User Mode Linux and i386, 7.0.14.

The checkers that find kernel bugs cost speed, so distribution kernels leave them out. A module
that passes its tests there was never checked for what they find.

```text
$ grep -E '^# CONFIG_(PROVE_LOCKING|DEBUG_ATOMIC_SLEEP|KASAN|KUNIT) ' \
      linux-headers-6.8.0-155-generic/.config
# CONFIG_KASAN is not set
# CONFIG_PROVE_LOCKING is not set
# CONFIG_DEBUG_ATOMIC_SLEEP is not set
# CONFIG_KUNIT is not set
```

* **Build a test kernel with the checkers on**: `CONFIG_PROVE_LOCKING` for lock order and
  context, `CONFIG_DEBUG_ATOMIC_SLEEP` for sleeping in atomic context, `CONFIG_KASAN` for
  out-of-bounds and use-after-free, and `CONFIG_DEBUG_KMEMLEAK` for leaks.
* **Run it in a virtual machine**, never on a host other people use. A module that oopses takes
  the whole kernel, and every session on it, down with it.
* **Load and unload the module in a loop** on that kernel, under load. Unload races
  (`[R:exit-waits-for-everything-init-started]`) appear only on unload.
* **Write the module's pure logic as KUnit tests**, and run them with
  `tools/testing/kunit/kunit.py run` in a User Mode Linux kernel, the default, or under QEMU.
  They need no hardware. For 7.0.14 the first run took 138 s, build included, and the tests 0.1 s.
* **Run the same tests with `--arch=i386` too.** A `long` has 32 bits there, and `jiffies` wraps five minutes
  after boot (`[R:jiffies-are-compared-with-time-after]`). That run took 204 s in QEMU.
* **Treat any lockdep or KASAN report as a failure**, even when the test passed. The checker
  reports a bug that has not yet happened.
* **Boot again after a lockdep report.** Lockdep turns itself off after the first one, so later runs in the
  same boot are clean for no reason. Run each test in its own boot.
* **Check `/proc/sys/kernel/tainted` after each run.** A taint the run caused is a finding.

Failure-mode check: **which checker in the kernel this test ran on could have reported the bug, and was it compiled in?**

The same argument for unsafe Rust, where the checker is Miri, is `[R:unsafe-code-runs-under-miri]`.

## Take a lock shared with an interrupt or a softirq with the variant that disables that context [R:a-spinlock-disables-every-context-that-takes-it]

> Written down from Linux Documentation/kernel-hacking/locking.rst (Unreliable Guide To Locking), Locking Between User Context and Softirqs, Hard IRQ Context, and the minimum-requirements table, at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; each wrong form reported by lockdep, and the _bh and irqsave forms clean, on a 7.0.14 debug kernel in a virtual machine, 2026-12-23.

A spinlock does not stop the CPU from being interrupted. If the interrupt handler takes the lock
its own CPU already holds, it spins, and the holder never runs again to release it.

```c
/* process context */
spin_lock(&dev->lock);             /* the IRQ can arrive here, on this CPU */
dev->pending++;
spin_unlock(&dev->lock);

/* interrupt handler */
spin_lock(&dev->lock);             /* spins on its own CPU: deadlock */

/* process context, fixed */
unsigned long flags;
spin_lock_irqsave(&dev->lock, flags);
dev->pending++;
spin_unlock_irqrestore(&dev->lock, flags);
```

* **List every context that touches the data** before choosing the lock: process, softirq,
  tasklet, timer, hard interrupt.
* **Shared with a hard interrupt**: take `spin_lock_irqsave` outside the handler. Inside the
  handler a plain `spin_lock` is enough: Linux runs a hard interrupt handler with interrupts off
  on its CPU.
* **Shared with a softirq, tasklet or timer**: take `spin_lock_bh` in process context.
* **Process context only, and the section may sleep**: use a mutex.
* **Prefer `irqsave` to `irq`** where you cannot prove that interrupts are on when the function is
  entered. `spin_unlock_irq` turns them on whatever they were before.
* **Hold a spinlock for a few lines and across no call** you have not read. The locking guide
  says five lines, with accessors such as `readb()` the only calls.
* **Say which lock guards which field, with `__guarded_by(&lock)`**, and build the file with clang 22 on a 7.0
  tree (`CONTEXT_ANALYSIS_name.o := y`). An access without the lock and a return that keeps it are then
  compile errors under `-Werror`. It does not know about interrupts: lockdep does.
* **Take two locks in one documented order everywhere.** Lockdep reports an order that is
  reversed anywhere, even when the deadlock has never happened.

Failure-mode check, for each lock: **which contexts take it, and does every one of them stop the others from interrupting it on its CPU?**

What may not be called under any spinlock is `[R:nothing-sleeps-in-atomic-context]`.

## Zero a whole struct with memset before filling the fields that are copied to user space [R:a-struct-for-user-space-is-zeroed-first]

> Written down from The .config of Ubuntu linux-headers-6.8.0-155-generic and /proc/config.gz of WSL 6.6.114.1-microsoft-standard-WSL2 -- read, and the program below run as userspace C built with gcc 13.3.0 under WSL, 2026-12-21; extended from commits rtw88 caa6a79, read 2026-12-23; the copies run in a module on a 7.0.14 debug kernel in a virtual machine, gcc 15.2.0, 2026-12-23.

The compiler need not write a struct's padding. Whether old bytes leak depends on the optimiser
and on the kernel's configuration, so a test that sees zeros proves nothing.

```c
struct reply { u8 kind; u64 value; };          /* 7 bytes of padding after kind */

struct reply r = { .kind = 1, .value = 2 };    /* padding not written */
memset(&r, 0, sizeof(r));                      /* padding zero */
r.kind = 1;
r.value = 2;
```

```text
gcc 13.3.0 -O0, stack dirtied with 0xAA first:
field by field:   01aaaaaaaaaaaaaa0200000000000000
designated init:  01aaaaaaaaaaaaaa0200000000000000
memset first:     01000000000000000200000000000000
```

* **`memset` the struct to zero, then set its fields**, before any `copy_to_user`, `put_user` of
  a struct, netlink message or file read. A designated initialiser zeroes the members it does not
  name, and gcc 13.3.0 at -O0 left the padding unwritten.
* **Do not count on the compiler flag.** The 7.0 kernel builds with `-fzero-init-padding-bits=all` where the
  compiler has it (gcc 15). That covers an initialiser. Field by field, a 7.0 module still sent seven bytes
  of a kernel address: `013b68028088ffff`.
* **Run `smatch -p=kernel`.** It names the hole: `check that 'r' doesn't leak information (struct has a
  hole after 'kind')`.
* **Zero a buffer allocated for user space**: `kzalloc`, never `kmalloc` and a partial fill.
* **Copy back only the bytes you wrote.** A fixed-size copy of a buffer filled to `n` bytes sends
  what lay beyond `n`.
* **The same holds for a device or the air.** A driver that rounds a transfer up to a block sends what
  lies after the frame. Pad and zero it first, as rtw88 now does (caa6a79).
* **Order a user-facing struct so it has no padding**, largest members first, with explicit
  `__u8 reserved[n]` fields that you zero. Padding the compiler never adds cannot leak.
* **Zero it yourself on every kernel, whatever `CONFIG_INIT_STACK_*` says.** Ubuntu 6.8.0-155
  sets `CONFIG_INIT_STACK_ALL_ZERO`. The WSL kernel
  6.6.114.1 sets `CONFIG_INIT_STACK_NONE`. A module that is clean on one leaks on the other.

Failure-mode check, for each struct that reaches user space: **which byte of it did no line of this code write?**

The same hole on the Rust side is `[R:memory-is-written-before-it-is-read]`.

## Copy user memory in once with copy_from_user, and return -EFAULT when any byte was not copied [R:a-user-pointer-is-copied-once-and-checked]

> Written down from include/linux/uaccess.h and include/linux/compiler_types.h (where, for sparse, __user is noderef and address_space(__user)) in Ubuntu linux-headers-6.8.0-155-generic; Linux Documentation/kernel-hacking/locking.rst and Documentation/dev-tools/sparse.rst at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; run on a 7.0.14 debug kernel in a virtual machine, with sparse built from git and smatch, 2026-12-23.

`copy_from_user` returns how many bytes it could not copy. A handler that returns that number
reports a partial copy to user space as a positive success.

```c
static long demo_ioctl(struct file *f, unsigned int cmd, unsigned long arg)
{
	struct demo_req req;

	if (copy_from_user(&req, (void __user *)arg, sizeof(req)))
		return -EFAULT;            /* not: return copy_from_user(...) */
	if (req.len > DEMO_MAX_LEN)        /* check the kernel copy, never the user one */
		return -EINVAL;
	return demo_run(f->private_data, &req);
}
```

* **Never dereference a `__user` pointer.** Use `copy_from_user`, `copy_to_user`, `get_user` or
  `put_user`, which check the address and survive a fault.
* **Turn any nonzero return into `-EFAULT`.** The return value is a count of bytes, never an
  error code.
* **Copy once, then check and use the kernel copy.** Reading a length from user memory, checking
  it, and reading it again lets another thread change it between the two reads.
* **Copy outside any spinlock.** A user copy can fault a page in, and that can sleep
  (`[R:nothing-sleeps-in-atomic-context]`).
* **Mark every user pointer `__user` and run `make C=1`.** Sparse then reports a user pointer
  used as a kernel one. The compiler alone does not. A cast from the `unsigned long` of an ioctl hides it:
  `*(u32 *)arg` gave no report, so cast to a `__user` type first.
* **Read the build log for `sparse is not available or not up to date`.** The 7.0 tree refused the sparse 0.6.4
  that Ubuntu ships, checked nothing, and the build ended with status 0.
* **Size the copy from the kernel type**, `sizeof(req)`, never from a length the user passed.

Failure-mode check, for each user pointer: **between the copy and the last use, can user space change the value this code checked?**

Checking the kernel copy and nothing else is `[R:parse-dont-validate]` at the user boundary.

## Size an allocation from a count with kmalloc_array, kvmalloc_array or struct_size, never with open multiplication [R:an-allocation-from-a-count-uses-the-checked-helpers]

> Written down from Linux Documentation/process/deprecated.rst, open-coded arithmetic in allocator arguments, and Documentation/core-api/dma-api-howto.rst, at docs.kernel.org; include/linux/slab.h and include/linux/overflow.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and the arithmetic below run as a userspace program built with gcc 13.3.0 under WSL, 2026-12-21; both allocations made in a module on a 7.0.14 debug kernel in a virtual machine, 2026-12-23.

A product of two 32-bit values wraps silently. The allocation then succeeds at a size the code
never meant, and a loop bounded by the count overruns it.

```c
u32 count = hdr.count, elem = hdr.elem_size;      /* 1073741825 and 16, from user space */
buf = kmalloc(count * elem, GFP_KERNEL);          /* count * elem == 16: 16 bytes */
buf = kmalloc_array(count, elem, GFP_KERNEL);     /* size_t: 17179869200, no wrap */
```

On a 7.0.14 debug kernel the first form got 16 bytes, and the loop that filled it gave a KASAN
out-of-bounds report. The second form returned `NULL`.

* **Use `kmalloc_array(n, size, gfp)` or `kcalloc`** for an array. Each returns `NULL` when the
  product overflows.
* **Use `struct_size(p, member, count)`** for a structure ending in a flexible array, and
  `array_size(a, b)` where you need the number itself. Both saturate at `SIZE_MAX` on overflow,
  so the allocation fails instead of shrinking.
* **On a 7.0 tree use `kmalloc_objs(*p, n, gfp)` and `kmalloc_flex(*p, member, n, gfp)`.** They take the size
  from the pointer's own type, so a wrong element size cannot be written. `deprecated.rst` asks for them.
* **Use `kvmalloc_array` for an array that can be large.** It falls back to `vmalloc` when no
  contiguous run of pages is free. Free it with `kvfree`. Never pass its memory to
  `dma_map_single`: a `vmalloc` buffer is contiguous only in virtual addresses.
* **Bound the count first** with a limit of your own. A checked multiply stops the wrap, not a
  request for a gigabyte.
* **Copy a sized buffer in with `memdup_user` or `vmemdup_user`**, which allocate and copy in one
  checked step.

Failure-mode check, for each allocation: **if every number in this size came from an attacker, what is the largest and the smallest it can be?**

The Rust side of a size computed from foreign numbers is `[R:a-returned-length-is-checked-against-the-buffer]`.

## Allocate without file-system reclaim under a lock that reclaim can take [R:an-allocation-under-a-reclaim-lock-does-no-reclaim]

> Written down from Commits zfs 1e9231ada, 0f8a1105e; lustre e6360b7a1, 7ebc1fce1; linux-exfat-oot 3071e02, diffs read -- read 2026-12-23.

When memory is low, `GFP_KERNEL` frees some before it returns: it runs shrinkers and evicts inodes, in your own
thread. If those need the lock that you hold, the thread waits for itself.

```c
mutex_lock(&cache_lock);                      /* the shrinker takes this one too */
p = kmalloc(4096, GFP_KERNEL);                /* may run the shrinker */

mutex_lock(&cache_lock);
flags = memalloc_nofs_save();
p = kmalloc(4096, GFP_KERNEL);                /* reclaim still runs, now without __GFP_FS */
memalloc_nofs_restore(flags);

if (!(sc->gfp_mask & __GFP_FS))               /* the shrinker needs this, or the second form hangs too */
        return SHRINK_STOP;
```

```text
lockdep, first form:   WARNING: possible circular locking dependency detected
                       fs_reclaim ... cache_lock ... *** DEADLOCK ***
second form:           silent
```

* **Allocate before you take the lock.** Then the question does not arise.
* **Test `sc->gfp_mask` in your shrinker, or take the lock there with `mutex_trylock`.** The mark does not stop
  shrinkers, it only tells them. On 7.0.14, with memory full and the region marked, a shrinker without the test
  ran 23 times in the thread that held the lock. Lockdep is silent about that, because it trusts the mask.
* **Mark the region, not the call**: `memalloc_nofs_save` in a file system, `memalloc_noio_save` in a block
  driver. It also covers what the functions you call allocate. A `GFP_NOFS` on one call does not.
* **Mark the threads and callbacks that reclaim itself needs**, such as writeback workers.
* **Teach lockdep the shrinker's lock at start.** The shrinker may never run in your tests. The example did
  this:

  ```c
  fs_reclaim_acquire(GFP_KERNEL);
  mutex_lock(&cache_lock);
  mutex_unlock(&cache_lock);
  fs_reclaim_release(GFP_KERNEL);
  ```

* **Do not write `GFP_NOFS` everywhere to be safe.** It fails more often when memory is low.
* **Set `WQ_MEM_RECLAIM` on a workqueue that reclaim waits for.** This was not run.

Failure-mode check: **if this allocation had to free memory first, which locks would it need?**

Allocating where sleep is not allowed at all is `[R:nothing-sleeps-in-atomic-context]`. The kernel that reports
this is `[R:a-module-is-tested-on-a-debug-kernel]`.

## Test a pointer from a function that returns ERR_PTR with IS_ERR, and read that function's failure convention first [R:an-error-pointer-is-tested-with-is-err]

> Written down from include/linux/err.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and its macros copied into a userspace program built with gcc 13.3.0 under WSL and run, 2026-12-21; nothing was loaded; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; a duplicate debugfs_create_dir returned 0xffffffffffffffef on a 7.0.14 kernel in a virtual machine, 2026-12-23.

An error pointer is not `NULL`. It is the errno, negated, cast to an address in the last 4095
bytes of the address space. A `NULL` test passes it on as a valid pointer.

```text
ERR_PTR(-ENOMEM) = 0xfffffffffffffff4, !p = 0, IS_ERR = 1, PTR_ERR = -12
```

```c
cls = class_create("demo");
if (!cls)                       /* never true: failure is ERR_PTR */
	return -ENOMEM;
if (IS_ERR(cls))                /* the test this function needs */
	return PTR_ERR(cls);
```

* **Read the failure convention of each function you call**, in its kernel-doc or its body.
  `class_create`, `debugfs_create_dir` and `kthread_run` return `ERR_PTR`. `kmalloc` returns
  `NULL`.
* **Test with `IS_ERR` and return `PTR_ERR`**, the callee's own error, unchanged.
* **Use `IS_ERR_OR_NULL` only where the function documents both.** Used as a habit, it hides
  which convention a function really has.
* **Store the pointer only after the test.** A field holding an error pointer is a fault for
  whatever reads it later, such as the exit function.
* **Write your own functions to one convention**, and say which in the kernel-doc `Return:` line.
* **The kernel's own script covers one direction.** `scripts/coccinelle/null/eno.cocci` reports `IS_ERR` on a
  `kmalloc` result. For a `NULL` test on `class_create` write a rule with your own list of functions.
* **Convert an error pointer with `ERR_CAST`** when passing it on as another pointer type.

Failure-mode check, for each returned pointer: **what does this function return when it fails, and does the test on the next line catch that value?**

An error pointer is a sentinel the kernel API imposes on C: the general case is `[R:no-sentinel-values]`.

## Check every in-kernel API against each kernel release the module ships to [R:an-in-kernel-api-is-checked-per-release]

> Written down from Linux Documentation/process/stable-api-nonsense.rst at docs.kernel.org; include/linux/device/class.h at torvalds/linux tag v6.3, and class.h and include/linux/timer.h in Ubuntu linux-headers-6.8.0-155-generic -- read, and the build below run with gcc 13.3.0 under WSL, nothing loaded, 2026-12-21.

The kernel promises no stable interface inside itself, in source or in binary. A function can lose
an argument, change what it returns, or be renamed in any release.

```c
cls = class_create(THIS_MODULE, "classapi");   /* the v6.3 form */
```

```text
$ make -C linux-headers-6.8.0-155-generic M=$PWD modules
classapi.c:10:15: error: too many arguments to function 'class_create'
```

* **List the kernel releases the module ships to**, by version and distribution. A module has no
  "supported kernels" until someone writes them down.
* **Build against every one of them, in CI.** A build that breaks is the cheap outcome. The costly
  one is a function that kept its signature and changed its meaning, which only reading the
  release's tree finds.
* **Read the API in the target tree**, not in a tutorial or in memory. The header in the tree you
  build against is the only description that is true for that kernel.
* **Put each version test in one compatibility header**, as `#if LINUX_VERSION_CODE >=
  KERNEL_VERSION(6, 4, 0)` around a wrapper. Tests scattered through the driver drift apart.
* **Prefer a feature test to a version test** where the kernel offers one. A distribution kernel
  often backports an API change into an older version number.
* **Upstream the driver** when it can be. Documentation/process/stable-api-nonsense.rst gives this
  as the only way to keep a driver working: the change that breaks an in-tree driver fixes it.

Failure-mode check: **on which listed kernel was this call last compiled, and who read its header there?**

That a tutorial is an inherited claim about the world is `[R:check-the-claim-you-inherit]`.

## Give an ioctl structure one layout, and set compat_ioctl [R:an-ioctl-struct-is-the-same-for-32-bit]

> Written down from Commits evdi f4a40e3; ovs 3fbd517ac; zfs f7b939bdb; lttng-modules 4343ec8; cryptodev-linux 3f9fef7, diffs read -- read 2026-12-23.

A 32-bit program has shorter pointers and longs, and on x86 it aligns a `__u64` to four bytes. Its call arrives
at `compat_ioctl` and not at `unlocked_ioctl`.

```c
struct bad { __u32 id; __u64 len; void *buf; };              /* 24 bytes, and 16 from an i386 program */
struct pad { __u32 id; __u64 len; };                         /* fixed types, and still 16 and 12 */
struct one { __u32 id; __u32 len; __aligned_u64 buf; };      /* 16 and 16 */

case ONE_SET:
        if (copy_from_user(&o, (void __user *)arg, sizeof(o))) return -EFAULT;
        return take(o.id, o.len, u64_to_user_ptr(o.buf));

        .unlocked_ioctl = kc_ioctl,
        .compat_ioctl   = compat_ptr_ioctl,
```

```text
i386 program               no compat_ioctl   with compat_ptr_ioctl
struct bad, _IOW           ENOTTY            ENOTTY: _IOW puts the size in the number, so the number differs
struct bad, _IO            ENOTTY            the driver read len 18434160128769916928 and a wild pointer
struct pad, _IOW           ENOTTY            ENOTTY
struct one, _IOW           ENOTTY            ok
```

* **Use only `__u32`, `__s32`, `__aligned_u64` and the like**, and order the fields so that no hole appears.
* **Carry a pointer as `__aligned_u64`**, and open it with `u64_to_user_ptr`. Fill it with
  `(uintptr_t)p`. A direct cast to `__u64` with `gcc -m32` extends the sign, so a high address comes out wrong.
* **Set `.compat_ioctl = compat_ptr_ioctl`** when every structure has one layout. No other code is needed.
* **Hold it with an assertion** in the shared header: `_Static_assert(sizeof(struct one) == 16, "ABI")`. Compile
  it with `-m32` and without.
* **Translate an old structure that has already shipped.** Define `struct compat_x`, copy it field by field, and
  use `compat_ptr` on its pointers.
* **Write with the matching size too.** LTTng wrote a `long` where the caller had room for 32 bits.
* **Put the size in the number with `_IOW`.** Then a wrong layout is refused and not misread, as the table
  shows.

Failure-mode check: **what does `sizeof` say about this structure with `-m32`?**

Zeroing the structure that goes back is `[R:a-struct-for-user-space-is-zeroed-first]`.

## Release the lock on every way out of the function [R:every-return-gives-back-the-lock]

> Written down from Commits zfs e53e60c0b, 436731276; rtw88 a48878b; lustre 4da7aead9; falcosecurity/libs 4596f08f, diffs read; lustre e8361646e, message read -- read 2026-12-23.

The error branch is the one that no test takes. It returns the right code, and the function works. The next
caller hangs, in another place and at another time.

```c
mutex_lock(&tbl_lock);
if (id > 8)
        return -EINVAL;                /* the lock is still held */
mutex_unlock(&tbl_lock);

guard(mutex)(&tbl_lock);               /* <linux/cleanup.h>: released on every way out */
if (id > 8)
        return -EINVAL;
```

```text
first form:   the caller got EINVAL; the second caller was in state D
              lockdep: WARNING: lock held when returning to user space!  1 lock held by io/108: (tbl_lock)
              smatch:  bad_find() warn: inconsistent returns 'global &tbl_lock'
              gcc W=1: nothing
second form:  nothing
```

* **Use `guard(mutex)(&lock)`** where the kernel has `linux/cleanup.h`, which came in 6.5. `scoped_guard`
  holds it for one block.
* **On older kernels leave through one label**: `ret = -EINVAL; goto out;`, with the unlock at `out`.
* **Do not mix `guard` and `goto` in one function.** Choose one.
* **When you add a `return`, a `goto` or a `break`, look for the lock above it.** A macro may hide a return.
* **Run smatch in CI.** It finds this without running the code, where the compiler is silent.
* **Make each error branch happen once on a debug kernel.** Lockdep speaks only for the paths that ran.
* **The same holds for `rcu_read_lock`, `preempt_disable` and a reference count.**

Failure-mode check: **for each return in this function, which line gave back the lock?**

Undoing the steps of `init` is `[R:init-unwinds-in-reverse-what-it-did]`.

## Module exit stops and waits for every timer, work item, thread and RCU callback before freeing what they use [R:exit-waits-for-everything-init-started]

> Written down from Linux Documentation/RCU/rcubarrier.rst and Documentation/driver-api/basics.rst (the timer_delete_sync and timer_shutdown_sync kernel-doc) at docs.kernel.org; include/linux/timer.h and include/linux/fs.h in Ubuntu linux-headers-6.8.0-155-generic -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; reproduced on a 7.0.14 debug kernel in a virtual machine, 2026-12-23: a timer deleted without waiting gave a KASAN use-after-free, a missing rcu_barrier an oops and a panic, and both waiting forms were clean.

Unloading frees the module's code and data at once. Anything that can still call into it, later, on
another CPU, crashes the kernel when it does.

```c
static void __exit demo_exit(void)
{
	device_destroy(cls, devt);            /* 1. stop new work arriving */
	timer_shutdown_sync(&demo.timer);     /* 2. stop and wait, cannot re-arm */
	cancel_work_sync(&demo.work);
	kthread_stop(demo.thread);
	rcu_barrier();                        /* 3. wait for queued call_rcu */
	kfree(demo.table);                    /* 4. only now free */
	class_destroy(cls);
	unregister_chrdev_region(devt, 1);
}
```

* **Stop new work first**: remove the device node, the sysfs file and the interrupt handler, so
  nothing can queue more.
* **Use the `_sync` form of every cancel**: `timer_shutdown_sync` or `timer_delete_sync`,
  `cancel_work_sync`, `cancel_delayed_work_sync`, `free_irq`. The plain forms return while the
  callback may still be running.
* **Shut down a timer that re-arms itself** with `timer_shutdown_sync`. A plain delete can lose
  the race with the callback arming it again.
* **Call `rcu_barrier()` when the module used `call_rcu()`**, after the last `call_rcu` and before
  the free. `synchronize_rcu()` does not wait for callbacks. Use `srcu_barrier()` for each
  `srcu_struct`.
* **Set `.owner = THIS_MODULE` in every `file_operations`.** The kernel then holds a reference
  to the module while a file is open, so it cannot be unloaded under an open file.
* **Free last, in the reverse order of init**, as `[R:init-unwinds-in-reverse-what-it-did]`
  lays out.

Failure-mode check, for each callback the module registers: **after exit returns, can anything still call it?**

A Tokio service has the same shape of problem: `[R:shutdown-waits-for-what-was-started]`.

## Module init undoes, in reverse order, every step that succeeded before the one that failed [R:init-unwinds-in-reverse-what-it-did]

> Written down from Linux Documentation/process/coding-style.rst, section 7 Centralized exiting of functions, at docs.kernel.org -- read 2026-12-21; the fixed form of its code sample compiled into a module against Ubuntu linux-headers-6.8.0-155-generic with gcc 13.3.0 and W=1, with no warning, under WSL, 2026-12-21; extended from commits rtw88 4247a89, 88014fe, 7678cdd, read 2026-12-23; reproduced on a 7.0.14 kernel in a virtual machine, 2026-12-23: without the unwind the second insmod failed with File exists.

When init fails, the kernel frees the module without calling its exit function. Every step that
succeeded before the failure must be undone by init itself.

```c
static int __init demo_init(void)
{
	int ret;

	ret = alloc_chrdev_region(&devt, 0, 1, "demo");
	if (ret)
		return ret;
	cls = class_create("demo");
	if (IS_ERR(cls)) {
		ret = PTR_ERR(cls);
		goto err_unregister_region;
	}
	dev = device_create(cls, NULL, devt, NULL, "demo");
	if (IS_ERR(dev)) {
		ret = PTR_ERR(dev);
		goto err_destroy_class;
	}
	return 0;

err_destroy_class:
	class_destroy(cls);
err_unregister_region:
	unregister_chrdev_region(devt, 1);
	return ret;
}
```

* **Give each acquired resource its own label**, named for what it undoes: `err_destroy_class`,
  not `err2`. Jumping to a label then undoes exactly the steps that succeeded.
* **Order the labels as the reverse of the steps.** A failure at step three jumps past the undo of
  step three and runs those of two and one.
* **Make `exit` the same ladder run from the top.** Exit undoes every step in the same reverse
  order. Write the two together, so that a new step gets its line in both.
* **Register with the outside world last.** A device node, a sysfs file or an interrupt handler
  can be reached the moment it exists. Set up everything it uses before creating it.
* **Return the callee's error**, `PTR_ERR` or `ret`, not a fixed `-ENOMEM`. Whoever loads the
  module sees only this number.
* **When a submit call fails, its completion callback never runs.** Whatever the callback would have
  freed is yours again. rtw88 leaked a buffer for each failed USB write (7678cdd).
* **Use the `devm_` helpers inside a driver's probe** where they exist. The driver core then
  undoes each step in reverse when probe fails or the device goes away.

Failure-mode check, for each `goto`: **if this step fails, which earlier steps stay registered with nothing to remove them?**

The Rust form of this, where `Drop` undoes each step, is `[R:a-handle-closes-itself]`.

## Compare jiffies with time_after, and keep zero out of it [R:jiffies-are-compared-with-time-after]

> Written down from Commits zfs 0b75bdb36; lustre bd1808a3a; ovs 4029c0435; wireguard-linux-compat 66e170c, diffs read -- read 2026-12-23.

The kernel starts `jiffies` five minutes before it wraps as a 32-bit number, so that this mistake shows itself.
On a 64-bit kernel it does not show, unless the value is kept in 32 bits.

```c
if (jiffies > deadline)                                 /* wrong across the wrap */
if (time_after(jiffies, deadline))                      /* compares the signed difference */
```

```text
KUnit, 7.0.14                                    64-bit, HZ 100     i386, HZ 250
jiffies soon after boot                          ffff8ad0           fffedb50
time_after(jiffies, 0)                           1                  0     so 0 is in the future, not "never"
start 50 ticks before the wrap, deadline 50 after:
  deadline > start                               0                  0
  time_after(deadline, start)                    1                  1
```

* **Use `time_after`, `time_before` and `time_after_eq`** for every comparison.
* **Keep "never" in a flag of its own**, or test it first. Open vSwitch took 0 as a very old time, and for the
  first five minutes it was not. WireGuard had the same fault.
* **Use `time_after32` for a stamp kept in a `u32`.** It wraps on a 64-bit kernel too: at HZ 1000 every 50 days.
* **Use `get_jiffies_64` for a time that may be long ago.** `time_after` is right only within half the range,
  which is 25 days at HZ 1000 in 32 bits.
* **Convert with `msecs_to_jiffies`.** A bare number is a different time on each `HZ`.
* **Use `ktime_get_boottime` when the time in suspend counts.** jiffies stand still there.
* **Run the tests on a 32-bit kernel**: `kunit.py run --arch=i386`. With the build it took 204 s in QEMU.

Failure-mode check: **what does this comparison say in the first five minutes on a 32-bit machine?**

A value that stands for "absent" is `[R:no-sentinel-values]`.

## Call nothing that may sleep while holding a spinlock, in an interrupt, or inside an RCU read section [R:nothing-sleeps-in-atomic-context]

> Written down from Linux Documentation/kernel-hacking/locking.rst (Unreliable Guide To Locking), at docs.kernel.org; include/linux/kernel.h and lib/Kconfig.debug in Ubuntu linux-headers-6.8.0-155-generic -- read, and the build below run with gcc 13.3.0 under WSL, nothing loaded, 2026-12-21; reproduced on a 7.0.14 debug kernel in a virtual machine, 2026-12-23.

The compiler and modpost do not know which context a function runs in. Only a kernel built with
`CONFIG_DEBUG_ATOMIC_SLEEP` reports the call, and only when the line runs.

```c
spin_lock(&lock);
buf = kmalloc(4096, GFP_KERNEL);   /* may sleep: wait for reclaim */
mutex_lock(&inner);                /* may sleep: wait for the owner */
msleep(1);                         /* sleeps */
left = copy_to_user(arg, &buf, sizeof(buf));   /* may fault a page in */
spin_unlock(&lock);
```

```text
$ make -C linux-headers-6.8.0-155-generic M=$PWD W=1 modules    # exit 0, no warning
```

* **Know the context of every function you write**: process context may sleep. Hard and soft
  interrupt handlers, timer callbacks, code under a spinlock, under `rcu_read_lock()`, or with
  preemption disabled may not.
* **Allocate before taking the lock**, with `GFP_KERNEL`. Where an allocation must happen inside,
  use `GFP_ATOMIC` or `GFP_NOWAIT` and handle `NULL`: these fail under memory pressure, which is
  when they are needed.
* **Copy to and from user space outside the lock.** Copy into a kernel buffer first, then take the
  lock. A user copy can fault a page in, and a fault can sleep.
* **Use a mutex for a section that must sleep**, and take it only from process context.
* **Call `might_sleep()` at the top of a function that may sleep.** On a debug kernel it reports
  every caller in atomic context, even on the runs where nothing actually blocked.
* **Run `smatch -p=kernel` and the kernel's `call_kern.cocci`.** smatch found an `msleep` under a spinlock, and
  the script a `GFP_KERNEL` one call below. Neither found all of our cases, so keep the debug kernel.
* **Treat `vmalloc`, `msleep`, `wait_event` and `schedule` as sleeping.** Each of them can
  block, and so can any function that calls one of them.

Failure-mode check, for each call inside a lock or a handler: **could this function wait for anything, and what else is spinning while it does?**

The choice of lock for each context is `[R:a-spinlock-disables-every-context-that-takes-it]`.

The kernel that reports this class is `[R:a-module-is-tested-on-a-debug-kernel]`.

## Size a per-CPU table by the highest possible CPU number, not by the count [R:a-cpu-number-is-not-below-the-cpu-count]

> Written down from Commits bcc 7e0784d3, 8338b3a7; cilium/ebpf 9bd3c36, fbb9ed8; libbpf b85e83f; abseil f040e96b; folly 4e762598c, diffs read -- read 2026-12-23.

CPU numbers have gaps. A machine with an offline CPU has fewer CPUs than its highest number says, and a
process in a cpuset may have two CPUs with the numbers 6 and 7.

```text
virtual machine, -smp 4,maxcpus=8, then cpu1 offline:
  online 0,2-3     possible 0-7     nproc 3     CPU 3 is in use, so a table of nproc entries has no slot for it

process allowed on CPUs 6 and 7 of 12:
  sched_getcpu() 7     nproc 2     sysconf(_SC_NPROCESSORS_ONLN) 12
```

* **Size a table that is indexed by CPU with the last number in `/sys/devices/system/cpu/possible`, plus one.**
  `libbpf_num_possible_cpus()` counts them, which is the same as long as the list has no gap. The value of a
  per-CPU BPF map has one entry for each possible CPU, in order.
* **Read `possible` or `online` as a list of ranges**, such as `0,2-3`. Do not read it as a count.
* **Go over the CPUs of the set, not from 0 to the count.** `perf_event_open` on an offline CPU gives `ENODEV`.
  Skip it, and keep the CPU number with the entry.
* **Take the number of threads from `sched_getaffinity`**, not from the machine. `nproc` and
  `std::thread::available_parallelism` do. A cgroup quota is one more limit.
* **Pin a thread to a number from the allowed set.** "Worker i on CPU i" fails in a container.
* **The thread can move after you read the number.** A slot by CPU is a hint, and it needs an atomic.
* **Test in a virtual machine with a CPU offline**: `echo 0 > /sys/devices/system/cpu/cpu1/online`.

Failure-mode check: **if this process may run only on CPUs 6 and 7, which index does it use, and how long is the
array?**

Keeping two CPUs off one line is `[R:no-false-sharing-on-a-hot-line]`.

## A measurement states whether it ran warm or cold, and matches production [R:a-measurement-matches-the-regime-it-reports]

> Written for the rust and java audiences.

> Written down from JMH and its samples (Aleksey Shipilev), whose existence is the standing claim that a hand-rolled microbenchmark on the JVM is wrong by default.

A measurement ran either warm or cold, and so does production. Two errors live here, and only one
of them has a reputation.

```text
Production:  a path that runs once a minute; a market-open burst into cold code;
             an error handler's first run of the day
Measured:    after the warm-up was discarded
Reported:    a warm figure no user will ever see
```

* **State which regime the measurement ran in, and check that it is the regime production runs
  in.** The rule is a scope match rather than a procedure. Say which regime was measured, say
  which regime production is in, and show they are the same.
* **Where production is warm, do not report a cold first execution.** A first execution runs
  interpreted or from cold instruction cache, with an untrained branch predictor and unpopulated
  page tables. On a managed runtime it has no compiled code at all. The figure can be one to two
  orders of magnitude worse than the steady state. It describes the warm-up rather than the work.
* **On the JVM, use a harness rather than a hand-rolled timing loop.** The escalation there is
  staged: interpreter, then C1, then C2, with on-stack replacement for long-running loops. It
  takes thousands of iterations. That is why a hand-rolled timing loop is wrong by default, and
  why a harness exists.
* **Where production is cold, keep the warm-up: it is the measurement.** This half gets no
  attention, because discarding warm-up looks like rigour. A path that runs once a minute is never
  warm. A market-open burst arrives into cold code. An error handler runs for the first time that
  day at the worst possible moment. For each of those, the warm figure is a number no user will
  ever see. The discarded warm-up *is* the production behaviour. Discarding it there is not
  hygiene; it deletes the measurement.
* **Where production is genuinely both, report two numbers.** A steady stream with cold bursts
  needs two measurements and two reported numbers. Do not average them into one meaningless
  figure.
* **Treat discarding warm-up as a scope decision, and take it deliberately.** This is
  `[R:measure-the-claim-not-a-subset]` applied to time rather than to a set. The warm-up samples
  are a subset. A scope decision taken by reflex manufactures a wrong number with the authority of
  having been measured.

Failure-mode check: **is the production path warm or cold when it matters, and which did I
measure?** If the benchmark discarded the first N iterations, name what production has that
corresponds to those iterations. If nothing does, the discarded part was the answer.

Two neighbours, deliberately separate:

* `[R:no-coordinated-omission]`: the instrument fails to take samples during the events that
  matter. Here the instrument takes them in the wrong regime.
* `[R:verify-the-abstraction-compiled-away]`: the optimiser removed the work the benchmark was
  timing. That is a warm measurement of nothing at all.

## An unbounded queue converts overload into latency instead of refusal [R:a-queue-without-a-bound-has-no-overload-behaviour]

> Written for the rust and java audiences.

> Written down from Little's Law (J. D. C. Little, 1961): L = lambda W, so for a queue that never refuses, wait grows without bound once arrival rate exceeds service rate.

Decide what the queue does when consumption falls behind production. Growing is not a decision.

```text
L = lambda W   =>   W = L / lambda
unbounded L    =>   unbounded W
```

Queue depth is latency. That is Little's Law, not a heuristic. With arrivals at rate lambda and
mean queue length L, the mean wait is L/lambda, so an unbounded L is an unbounded wait. A queue
with no capacity limit therefore has no latency limit. Nothing holds a latency requirement stated
anywhere upstream of it.

The failure has a shape that makes it late to diagnose. Producers never block, so nothing upstream
reports a problem. Throughput looks correct, because every item is eventually processed. The only
symptom is that latency climbs monotonically. By the time it is visible, the backlog is doing work
nobody wants. Every item consumed is already stale, so capacity goes on answers to questions whose
moment has passed. That is why the system does not recover when load returns to normal. It must
drain first, at the same rate that fell behind.

* **Bound the queue, and choose the behaviour at the bound.** Four behaviours are legitimate. The
  choice is a domain decision, not a technical one.
* **Block the producer** for real backpressure. The slowest consumer sets the rate for everyone,
  and the pressure propagates to whoever can actually shed it. It is wrong where the producer must
  not be stopped, the regime `[R:no-stall-inside-a-publication-window]` is about.
* **Drop the oldest** for market data, sensor readings and telemetry. A stale tick has negative
  value, and the newest is the only one worth having.
* **Drop the newest** where the backlog is a fair queue and latecomers have not been promised
  anything.
* **Reject, and say so,** for order entry and anything whose fate a caller must know. A silently
  dropped order is worse than a refused one by the whole width of the trust the caller placed in
  the call.
* **Do not leave the choice unmade; make one of the four.** Not choosing selects a fifth behaviour
  that nobody would choose deliberately. The queue absorbs everything, degrades every item's
  latency equally, and eventually fails by exhausting memory. On a managed runtime it may fail
  instead by a collection pause the backlog itself causes. That pause slows the consumer further.
  It is the closest thing in production to a feedback loop with the wrong sign.
* **Keep a queue unbounded only where the bound genuinely lives elsewhere, and say which, in the
  code, next to the queue.** Either its producers are rate-limited upstream, or its consumer is
  provably faster than any possible arrival rate. An unbounded queue with a stated reason is a
  decision. One without a reason is the absence of a decision, wearing the same shape.

Failure-mode check: **if consumption falls behind production for ten seconds, what does this queue
do and who finds out?** If the answer is "it grows" and "nobody", there is no overload behaviour
here, only an overload symptom waiting.

## Say that you sleep, use a full fence, then look at the queue again [R:a-sleeper-looks-again-after-it-says-it-sleeps]

> Written down from Commits seastar 788c46cb; glommio 68552c2; liburing 744f415; tokio 7c8b8877, diffs read; scx ef5e1c2f, message read -- read 2026-12-23.

A producer skips the costly wake when nobody sleeps. That is two threads who each write one variable and read
the other's. Without a full fence each may miss the other's write, and x86 does this too.

```rust
// the consumer, before it sleeps           // the producer
asleep.store(true, Relaxed);                work.store(true, Release);
fence(SeqCst);                              fence(SeqCst);
if work.load(Acquire) { return run(); }     if asleep.load(Relaxed) { wake(); }
park();
```

```text
                                            loom 0.7.3          x86, 300000 rounds
store Release, load Acquire, no fence       finds lost wake     both missed each other in 46
the fence, but no second look at the work   finds lost wake     not run
the fence and the second look               passes              0
```

* **Put a `SeqCst` fence between the store and the load on both sides.** Release and acquire do not order a
  store before a later load.
* **Keep `Release` and `Acquire` on the work as well.** The fence settles who sees whom, not the item behind the
  flag. With `Relaxed` on both, loom reported a concurrent read and write of the item.
* **Use a wake that is remembered**: `unpark`, a semaphore, an eventfd. It can come after the second look and
  before the park. A `notify_one` without the lock is lost there, and loom found the hang.
* **Look at the work again after the flag is set.** The first look is only for speed.
* **Clear the flag when you wake, and look once more.** scx had lost work after that step.
* **For a ring with `IORING_SETUP_SQPOLL` the kernel thread is the sleeper.** Put a full fence after the tail
  store and before you read `NEED_WAKEUP`. liburing had missed it.
* **Do not just remove the fence because it is slow.** Remove the sleep: busy-poll where the deadline asks for
  it. Or let the sleeper call `membarrier`, as glommio does, and the producer needs only a compiler fence.
* **Prove it in loom with a fence, not with `SeqCst` on the accesses.** loom does not model those fully.
* **A timeout in the park hides this.** The item is only late. Count the parks that end by timeout with work
  waiting.

Failure-mode check: **if both sides run at the same moment, which fence makes one of them see the other?**

Why a green test does not settle this is `[R:verify-ordering-on-the-weakest-target]`. What the wake costs is
`[R:transient-state-is-not-a-terminal-state]`. The same lost wakeup under a lock is
`[R:a-wakeup-finds-only-those-who-sleep]`.

## A structure is correct only under the concurrency regime its proof assumed [R:a-structure-keeps-the-regime-it-was-proved-under]

> Written for the rust and java audiences.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores -- where the regime is stated in the algorithm's name and nowhere in its code.

MPSC means multi-producer, **single**-consumer, and the single is a precondition rather than a
description. Vyukov's `mpscq_pop` reads `self->tail`, walks from it, and writes it back. That is
a plain load and a plain store, unsynchronised, because exactly one thread was assumed to be
executing them. Two consumers interleave there. Both can return the same node, or one can lose a
node entirely. Neither outcome raises anything: there is no assertion, no lock to contend and no
error path. The queue returns plausible values, and the program continues with a duplicated or
vanished item.

```rust
// The regime in the type: the queue hands out exactly one consumer handle.
pub fn mpsc<T>() -> (Producer<T>, Consumer<T>) { todo!() }

impl<T> Consumer<T> {                       // Consumer is neither Clone nor Sync
    pub fn pop(&mut self) -> Option<T> {    // &mut self: the borrow checker
        todo!()                             // enforces one caller at a time
    }
}
```

* **Read the regime out of the structure's correctness argument, then name what in the code
  prevents violating it.** "The documentation says single-consumer" is not a mechanism.
* **Expect a violation to stay silent, and to wait for load.** That silence is the whole problem,
  and load compounds it. Two consumers running a hundred operations may never interleave in the
  window that matters. The test suite passes, the staging soak passes, and the interleaving
  arrives with production traffic. From the outside, a defect that appears only under conditions
  you cannot reproduce is indistinguishable from a defect somewhere else entirely.
* **Put the regime in the type, where the language allows it.** Hand out exactly one consumer
  handle at construction. Make it neither `Clone` nor `Sync`. Take `&mut self` on `pop`, so the
  borrow checker enforces exclusivity. Then "two consumers" is not a bug to find but a program
  that does not compile. This is `[R:make-illegal-states-unrepresentable]`, and
  `[R:typestate-for-protocols]` where the regime changes across a structure's lifetime.
  It is the highest-leverage instance of that discipline in the whole domain. The alternative control is a sentence in a
  header comment, and the failure it prevents is unattributable.
* **Where the language will not carry the regime, make the control something that runs.** Java
  has no such handle. In a debug build, record the owning thread on first use and assert it on
  every later call. Or route all consumption through a single object whose construction is the
  only place the invariant is stated. A comment is not a control
  (`[R:guarantee-needs-a-reader]`).
* **Check the whole class, not only queues.** The other members fail the same way:
  * an SPSC ring with two producers;
  * a structure documented as not reentrant, entered from a signal handler or a callback;
  * a `HashMap` reached from two threads, because the field that held it became shared three
    refactorings later;
  * an iterator held across a mutation.

  In each case the regime was a hypothesis of the correctness argument, and nothing in the
  artefact records it.

Failure-mode check: **what regime does this structure's correctness argument assume, and what
would fail if I violated it right now?** If the honest answer is "the name says so" or "we are
careful", the structure is unguarded. The next person to reach for it will not know.

## Memory that has never been touched is not yet memory [R:allocated-is-not-resident]

> Written for the rust and java audiences.

> Written down from Ulrich Drepper, "What Every Programmer Should Know About Memory" (2007), on demand paging and the cost of a first touch.

Pre-allocating is not preparing. A successful allocation buys address space. The page arrives on
first touch, and the touch is what costs.

`malloc` and `mmap` hand back virtual addresses. Physical pages are supplied lazily. The first
write to each page traps into the kernel, which finds a frame, zeroes it and maps it. It zeroes
the frame because the previous tenant's data must not leak.

```text
Startup:   allocate a one-gigabyte buffer      not yet written
Hot path:  first pass of writes over it        roughly a quarter of a million
                                               page faults, one per page
Check:     no allocation on the hot path       satisfied: nothing called the
                                               allocator, and it measures the
                                               wrong thing
```

* **On a path with a deadline, write to every page the path will touch, at startup**, before any
  real work arrives. The touch must be a write. A read of an untouched page may be served by the
  shared zero page, and proves nothing. On the JVM, `-XX:+AlwaysPreTouch` does this for the heap.
  It is worth the slower startup precisely because it moves the cost off the path that has a
  bound.
* **Then pin it: `mlockall(MCL_CURRENT | MCL_FUTURE)`, and no swap on the box.** Residency is not
  permanent once achieved. Pages can be reclaimed under memory pressure, or swapped. A long-lived
  process that touched its buffers at startup and then left them idle can fault again, on a path
  that has been fault-free for a week. So the remedy has two halves. Doing only the first is a
  common and expensive mistake.
* **Touch from the thread that will own the memory, not from the thread doing the setup.** On a
  multi-socket machine the first write also decides *placement*: a page is allocated on the node
  of whoever faults it. The obvious way to satisfy this rule is one loop in the initialisation
  thread, walking every buffer. That puts every page on that thread's node. A worker pinned to
  the other socket then reads all of it across the interconnect, at roughly twice the local
  latency. The path is now fault-free and entirely remote: a slower steady state, bought with a
  faster first message.
* **Pin the owning threads first, then let each of them touch what it will use.**
* **Make huge pages their own decision, not a default.** They change the arithmetic in both
  directions. Fewer, larger pages mean fewer faults and less TLB pressure, but each fault is
  bigger. Transparent huge pages bring a defragmentation path that can stall a thread for
  milliseconds at exactly the wrong moment.
* **If you choose huge pages, prefer explicit ones reserved at boot to leaving THP on `always` and hoping.**
  Explicit huge pages avoid that stall. Leaving THP on `always` and hoping is the shape this
  domain keeps having to name.

Failure-mode check: **has every page this path will touch been written to, by the thread that
will read it, and what stops it being reclaimed?** It is three questions. Answering only the
first leaves a system that is fast until it goes idle. Answering only the first two leaves one
that is fast on a single socket.

`[R:no-allocation-on-the-hot-path]` is the sibling, and neither subsumes the other. That one is
about entering the allocator; this one is about the memory the allocator already returned.
`[R:answer-the-requirement-at-its-layer]` is why the remedies are all a memory policy, a lock or
a boot parameter: no choice of container or crate reaches this.
`[R:no-stall-inside-a-publication-window]` is where it bites hardest. A page fault taken between
a writer's two stores holds the window open for its whole duration.

## Answer a requirement at the layer it lives at [R:answer-the-requirement-at-its-layer]

> Written for the rust and java audiences.

A requirement about the machine is not answered by picking a faster crate, a better-reputed
transport, or an asynchronous API. Those are library-level decisions. They may be correct, and
they may even help. But they do not *hold* a systems-level constraint. Treating them as though
they do converts an open question into a closed one with nothing behind it.

```text
Requirement:  do not fault a page on the send path
Not held by:  a faster crate, a better-reputed transport, an asynchronous API
Held by:      a pre-faulted and locked mapping
```

* **Before choosing anything, state which layer the requirement lives at, and satisfy it there.**
  Requirements about the machine include: do not perturb a neighbouring isolated core, do not
  fault a page on the send path, do not take a lock a real-time thread contends for.
* **Name what holds the requirement at that layer**: a CPU affinity mask, an isolated core list,
  a memory policy, a pre-faulted and locked mapping, a thread priority, a cgroup. If the answer to
  "what holds this?" is the name of a library, the requirement is unheld.
* **Leave a requirement open rather than close it at a layer that cannot keep it.** The failure is
  not the wrong choice; it is the wrong ledger entry. A constraint marked satisfied stops being
  examined. An open constraint is still visible to the next person. So leaving it open is
  strictly better.
* **Then run the second pass.** `[R:attack-the-design-in-a-second-pass]` exists because the
  person who chose the mechanism is the last person able to see that they answered at the wrong
  layer.

Failure-mode check: **what holds this requirement, and is the answer the name of a library?**

Two rules meet here, and neither subsumes this one:

* `[R:measure-cost-per-task]` governs *how to choose* a mechanism: by what it actually costs and
  touches, never by reputation. Its failure-mode check asks under what configuration the mechanism
  causes the exact harm it was chosen to prevent. That check is necessary and not sufficient: a
  mechanism can pass it and still be the wrong layer to have asked at.
* `[R:guarantee-needs-a-reader]` is the general form of the ledger failure: a claim with nothing
  reading the state it asserts. This rule is the shape that claim takes when the state is a
  property of the machine rather than of the code.

## Attack the design in a separate pass, and build nothing in it [R:attack-the-design-in-a-second-pass]

> Written for the rust and java audiences.

> Has recurred 1 time(s) since it was written; most recently 2026-09-14.

The pass that produced a design cannot review it. It carries every assumption that went into the
design, including the ones nobody stated. It reads the output as confirmation, because
confirmation is what it was optimising for. A review folded into the build is not a weak review.
It is the build, wearing a different label.

```text
Evidence:  the install command exited zero and printed nothing
Read as:   a successful install
Opposite:  the old binary was already there, and nothing was rebuilt
```

* **When a component is finished, do a second pass whose only job is to attack it.** Build
  nothing in that pass. Separate it from the build in time and in intent, and give it the four
  jobs below.
* **Justify the choice against the simpler alternative that was not taken.** Ask "why not the
  obvious thing", not "is this good". If the obvious thing was never considered, that is the
  finding.
* **Walk the failure modes out loud.** Under what configuration does this do the thing it was
  chosen to prevent? What does it do under saturation, on a cold cache, on the first message
  after an idle period, and when the peer is slow rather than absent?
* **Prove the stated constraint; do not restate it.** "It does not perturb the isolated cores" is
  a claim. The affinity mask, the thread inventory and the measurement are the proof.
  `[R:answer-the-requirement-at-its-layer]` is what this pass is usually checking.
* **Ask what the evidence would look like if the opposite were true.** An artefact that exists, a
  command that exited zero and a test that passed are all compatible with the work never having
  happened. That is `[R:verdict-survives-the-channel]`, and it is the single most common thing
  this pass catches.
* **Make the pass mandatory for anything latency-sensitive.** There the failure does not announce
  itself. A design that perturbs a neighbouring core, allocates on a send path, or faults a page
  under load still passes every functional test. The cost appears as unexplained tail latency
  somewhere else entirely. Somebody who was not there meets it days later, and can attribute it
  to nothing.

Failure-mode check: **did a separate pass that built nothing walk the failure modes, justify the
choice against the simpler alternative, and ask what the evidence would show if the opposite were
true?**

## A latency-bounded path does not enter the allocator [R:no-allocation-on-the-hot-path]

> Written for the rust and java audiences.

A path with a latency bound owns its memory before the path starts. A bound you can state about
an algorithm is a bound on the algorithm. Allocation is how it stops being a bound on the
program.

```rust
fn encode(m: &Msg) -> Vec<u8>                 // returns an owned buffer: allocates
fn encode(m: &Msg, out: &mut [u8]) -> usize   // writes into the caller's buffer
```

* **Allocate before the path starts, not on it.** The fast path of a modern allocator is a few
  nanoseconds and a handful of instructions. Its slow path takes a lock, refills an arena, asks
  the kernel for pages, faults them in on first touch, or, on a managed runtime, stops the application. These
  are not rare events that an average can absorb. They are the tail, and the requirement was
  written about the tail.
* **On a managed runtime, govern the path by the allocation rate it sustains, not by the
  collector's advertised pause.** A concurrent collector does not remove the cost; it changes
  what you pay and when. ZGC and Shenandoah move the bulk of the work off the stop-the-world
  pause. That is why their pause figures are quoted in sub-milliseconds, and why readers then
  take those figures to mean "allocation is free here". They are not the same claim.
* **Count the collector's concurrent cost and its allocation stalls.** The collector now runs
  alongside the application. It competes for cores and memory bandwidth with the path that has
  the deadline. When the allocation rate outruns what it can reclaim concurrently, it stalls the
  allocating thread until it can. That allocation stall does not appear in the pause metric at
  all. Quoting the pause is the managed-runtime instance of `[R:measure-the-claim-not-a-subset]`:
  a real measurement of one thing, offered against a claim about another.
* **Use an intrusive queue, and keep its API from boxing each message.** In an intrusive queue
  the node is a field inside the caller's message, already allocated and already resident. So
  enqueue stores pointers and never asks anyone for memory. That is why a lock-free queue worth
  using is intrusive. An API that boxes each message undoes the queue's entire argument, and
  every benchmark of the queue itself stays intact. This is
  `[R:answer-the-requirement-at-its-layer]`: the requirement is held one layer above where it
  was measured.
* **Look for allocation that never says the word.** Each of these allocates: a vector that
  grows, a hash map that rehashes, a formatted log line, a boxed closure, a trait object
  returned by value, a collected iterator, an error type that carries a `String`. In Java, every
  one of those, plus autoboxing and varargs.
* **Make allocation fail loudly instead of relying on memory.** The control cannot be "remember
  not to allocate". Pre-size every collection, and assert that its capacity never changes. Take
  the buffer as a parameter instead of returning an owned one. Where the platform allows it,
  install an allocator that aborts when called from a thread marked hot. A path that cannot
  allocate without failing loudly is `[R:prefer-by-construction]`. A path that is merely meant not to
  allocate is prose.
* **Pre-fault and lock the pages too, as a separate argument.** It is the same argument one level
  down, and it must be made separately. Memory that is allocated but never touched is not
  resident. So the first write on the send path is a page fault, whether or not anything called
  the allocator.

Failure-mode check, for every call on a bounded path: **what does this do when the allocator
takes its slow path, and what proved this cannot reach the allocator at all?**

## A load generator that waits for the system deletes the system's worst latencies [R:no-coordinated-omission]

> Written for the rust and java audiences.

> Written down from Gil Tene, "How NOT to Measure Latency"; and HdrHistogram's recordValueWithExpectedInterval, which exists to correct it.

A closed-loop generator sends a request, waits for the response, then sends the next. It is the
natural way to write one, and it measures the wrong thing. When the system under test stalls, the
generator stalls with it. The figure it reports is then not a percentile of the system's
behaviour.

```text
Intended rate: one request every 10ms.   The system stalls for one second.
Closed loop:   issues one request in that second, records one sample of 1000ms.
Open loop, or a real user population:  issues a hundred.
               The first waits 1000ms, the next 990ms, the next 980ms, down to the last.
               The stall's true contribution: a hundred samples averaging about 500ms.
```

The error is neither small nor noisy. Ninety-nine of the hundred worst samples were never taken,
so they cannot appear at any percentile. The tail is the only part of the distribution anyone
asked about. It is computed over a sample set with the bad events systematically removed. That
is how "the 99.9th percentile is 2ms" and "the 99.9th percentile is 800ms" can both be
measurements of the same system on the same afternoon.

Three properties make it worse than ordinary measurement error. They are why it needs a rule, not
care:

* **It is systematic, not random.** Running longer, repeating the experiment, or averaging across
  runs does not reduce it. Every run omits the same events for the same reason.
* **It always flatters.** The bias has one direction. A number that is wrong in an unknown
  direction invites suspicion; a number that is always optimistic gets believed.
* **It scales with the badness it hides.** The worse the stall, the more samples the generator
  fails to take. So the measurement degrades fastest exactly where the system does.

The actions:

* **Before reporting any latency figure, ask: when the system under test stalls, does my load
  generator stall with it?** If it does, the figure is not a percentile of the system's
  behaviour.
* **Drive load open-loop, at a stated rate.**
* **Record each request's latency from the time it was due to be sent**, not from the time the
  generator got round to sending it.
* **Where a closed-loop harness cannot be replaced, correct the recording.**
  `recordValueWithExpectedInterval` exists for precisely this. It is not an optional refinement.
* **Report the intended rate beside the percentile.** A tail latency with no load attached to it
  is not a measurement of anything. `[R:no-retry-loop-on-a-contended-path]` makes the same point
  about producer counts.

Failure-mode check: **what stops my instrument from taking a sample, and would it stop at the
moments I care about?**

`[R:measure-the-claim-not-a-subset]` is the near neighbour, and the two are deliberately separate.
There, an analyst measures a narrower set than the claim covers and manufactures a discrepancy;
the remedy is to state the scope. Here the instrument silently deletes samples while the analyst
does everything right. The scope looks identical, and the remedy is in the harness, not in the
reasoning. Both are one family, a subset wearing the whole, with a different mechanism and a
different fix.

## Two hot values on one cache line contend without sharing anything [R:no-false-sharing-on-a-hot-line]

> Written for the rust and java audiences.

> Written down from Ulrich Drepper, "What Every Programmer Should Know About Memory" (2007), §3.3 on cache coherency and §6.4 on multi-threaded optimisation; extended from commits disruptor bd5d7d8; tokio 5260a867, 38d1bcd9; aeron 5199e94d3, read 2026-12-23; extended from commits dpdk 1aa79b747b, a7ba9d0489, 0b765b4335; crossbeam 0f81a69, 4bb27db; ovs 15ba075d3, read 2026-12-23; measured with rustc 1.100.1 on a Ryzen 9 5950X, 2026-12-23.

Coherence is maintained per line, not per variable: 64 bytes on x86-64 and most ARM, 128 on
some Apple parts. Two independent counters declared next to each other occupy one line. A write
by core A invalidates core B's copy, and B's next write must fetch it back. The threads never
touch a common value and never take a lock. They pass one line back and forth, at the cost of a
cross-core transfer each time. Nothing in the source says "shared", which is why this survives
review. The code is correct, the design is correct, and the layout is the defect.

```rust
struct RingShared { head: AtomicUsize, tail: AtomicUsize } // adjacent: one line

#[repr(align(128))]                                        // see below for 64 or 128
struct Line(AtomicUsize);
struct RingPadded { head: Line, tail: Line }               // separated
```

* **Know which cache line each hot field lands on, and who writes each line.** Sharing a line is
  sharing, whatever the program thinks it is doing.
* **Look first at the head and tail of a queue.** This is the instance worth memorising, in the
  structure this domain keeps reaching for. In a ring buffer or queue, only producers write the
  head and only consumers write the tail. Declare them as two adjacent fields, and every enqueue
  invalidates the line the consumer reads its tail from. The queue was chosen so that two
  threads would not contend, and the field order gave the contention back.
* **Check the other reliable sites**: an array of per-thread or per-core counters indexed by
  id; a lock placed immediately before the data it protects; a flag beside the buffer it guards;
  any struct where a hot mutable field sits next to a hot read-only one. In that last case the
  readers are invalidated by every write, even though they never write.
* **Separate what different cores write.** In Rust, put `#[repr(align(128))]` on the field's
  wrapper type, or use `crossbeam_utils::CachePadded`.
  In C, pad either side. On the JVM, use `@Contended`. It does nothing unless
  `-XX:-RestrictContended` is set; miss that detail and the fix is a comment. To compile it you also need
  `--add-exports java.base/jdk.internal.vm.annotation=ALL-UNNAMED`.
* **Choose 64 or 128 for the machine, and measure.** Some processors fetch the next line as well, so two
  lines side by side still disturb each other. crossbeam aligns to 128 on x86-64 and aarch64, and DPDK adds
  a guard line after each per-core block. On a Ryzen 9 5950X two threads needed 1.64 ns for each write on
  one line, 0.51 at 64 bytes apart and 0.39 at 128. On another pair of cores 64 and 128 were equal.
* **Do not trust hand-written padding fields on the JVM.** Since JDK 15 it may place other fields between
  them. The Disruptor had to change its own (bd5d7d8). Measure with JOL.
* **Then verify the separation survived.** An allocator that returns a less-aligned block can
  drop the alignment. So can a `Vec` of padded elements whose base is not aligned, or a field
  the compiler reordered. `[R:verify-the-abstraction-compiled-away]` applies exactly: the padding
  is a claim about the emitted layout, so read the layout rather than the source.
* **Pad what is measurably contended, and nothing else.** Every padded field is cache the rest
  of the program does not get. A struct padded everywhere on principle trades a contention
  problem for a capacity problem. That is the same mistake, with better intentions.

Failure-mode check: **which line does each of these hot fields land on, and which cores write
that line?** If the answer needs a diagram of the struct, draw it. That diagram is the design.

## A contended path completes in a fixed number of steps, or its worst case is unbounded [R:no-retry-loop-on-a-contended-path]

> Written for the rust and java audiences.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores (sites.google.com/site/1024cores); corrected 2026-12-23 on JDK 25, from a run of both pushes at 1 to 16 threads on x86.

On a path many writers contend for, prefer a structure whose writer side is a single
unconditional atomic operation over one that retries until it wins.

```rust
// Vyukov MPSC push: one exchange, which cannot fail.
let prev = self.head.swap(node, AcqRel);  // attempts: one, with 1 producer or 60
(*prev).next.store(node, Release);        // then the back-link

// Treiber push: compare-and-swap until this writer wins.
loop {
    let head = self.head.load(Acquire);
    (*node).next = head;
    if self.head.compare_exchange(head, node, Release, Relaxed).is_ok() {
        break;                            // attempts: no bound the code can state
    }
}
```

* **Make the writer side one unconditional atomic operation.** The Vyukov MPSC enqueue swaps the
  new node into the head with one atomic exchange, then stores the back-link. The exchange cannot
  fail, so it cannot be retried. The number of attempts is one, whether one producer is pushing
  or sixty.
* **Treat that as a bound on steps, not on time.** That difference is the whole of what this rule
  does and does not promise. Under contention, an exchange still has to take the cache line
  exclusively. The line can be in only one core's cache at a time, so sixty producers hammering
  it queue for it. The *time* for one enqueue grows with the number of contenders, even though
  the *step count* does not.
* **Choose the exchange because its worst case is a queue you can reason about, not because it is
  free.** Wait-freedom buys two things: the growth is linear, and every attempt makes progress. A
  retry loop has no such floor, and an unlucky writer can lose repeatedly. More contenders both
  lengthen each round and make losing more likely. So the tail grows faster than linearly, and
  has no bound the code can state.
* **Justify a Treiber-style CAS loop before using it.** It reads the head, builds the node,
  compares-and-swaps, and goes round again if somebody else got there first. Every individual
  operation is cheap. The structure is lock-free by the textbook definition, which guarantees
  that *the system* makes progress. It guarantees nothing whatever about *this writer*, which may
  lose arbitrarily many times.
* **Read lock-freedom as a property of the ensemble, and latency as a property of the
  individual.** Lock-freedom is a liveness property of the ensemble. The two are routinely
  confused, because the word "free" is doing work it was never asked to do.
* **Read the progress guarantee per role, never for the structure as a whole.** Vyukov's own
  summary is "wait-free and fast producers", and it is exact about producers. The consumer of the
  same queue is **obstruction-free**: a producer descheduled mid-push can hold it up. That is the
  algorithm's listed disadvantage, not a subtlety of it. A structure described by the guarantee of
  its best-served role gets adopted for the role it serves worst.
* **Report every producer-side latency with the producer count it was taken at.** This
  measurement trap is what makes this a rule rather than a preference. At two producers a retry loop's mean
  looks fine, because most attempts succeed first time. The tail moves first and moves faster, and then the
  mean goes too. Pushing without a pause on JDK 25 took 1.1 attempts at 2 threads, 2.3 at 8 and 5.1 at 16,
  with a worst case of 113. The mean was then 7 times that of the exchange, and the 99th percentile 20
  times. A benchmark at two producers and a production deployment at
  thirty-two are not the same experiment. A load test at a low producer count cannot see it.

Failure-mode check, before adopting any lock-free structure on a contended path: **how many times
can one writer go round before it succeeds, and what bounds that number?** If the answer is "in
practice, not many", the path is unbounded and nothing holds it.

* `[R:measure-cost-per-task]` is the general form: choose by what a mechanism actually costs,
  never by its reputation. "Lock-free" is exactly the kind of reputation it warns about.
* `[R:answer-the-requirement-at-its-layer]` is the sibling that catches the other half. A bounded
  producer path is a property of the algorithm. It does not survive being wrapped in something
  that allocates or takes a lock.

## A writer that can be stopped mid-publication makes the reader's latency the scheduler's [R:no-stall-inside-a-publication-window]

> Written for the rust and java audiences.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores (sites.google.com/site/1024cores).

Before you adopt a structure whose publication is two stores, name everything that can stop
the writer between them. The reader's worst case is however long that lasts.

The window is the one the reader-side rule describes, seen from the other end. A producer in
Vyukov's MPSC queue performs the exchange. At the point his source marks `(*)`, it has become
the head, and the previous node does not yet point to it. If the producer is stopped there, the
consumer cannot reach an item that is already in the queue. His own summary is blunt: *"If
producer blocked in (*), then consumer is blocked too."*

```rust
let prev = head.swap(node, AcqRel);    // store 1: node is now the head
// (*): a producer stopped here leaves the consumer unable to reach node
(*prev).next.store(node, Release);     // store 2: node is now reachable
```

So the consumer's latency bound is not a property of the queue. It is a property of whatever
can suspend a producer inside the window:

* Cancellation. A thread cancelled inside the window never closes it. The item is unreachable
  permanently, not slowly: this is a deadlock, not a delay.
* Preemption. The producer loses its timeslice, or a higher-priority thread takes the core. The
  consumer waits for the producer to be scheduled again.
* A safepoint or a collection pause. On a managed runtime the runtime stops the producer, not
  anything in the code. The window is held for the whole pause.
* A page fault on the node's own memory. That is why `[R:no-allocation-on-the-hot-path]` and its
  pre-faulting paragraph are load-bearing here, not merely adjacent.
* Migration, steal time, a debugger, a signal handler that runs long.

The remedies are all at the systems layer, and that is the point.

* **Enqueue only from a thread that cannot be cancelled, and keep insertions outside
  cancellable sections.** The C11 implementation of this algorithm says exactly this. It
  recommends a cooperative threading model instead.
* **Never enqueue from a signal handler, a finalizer, or any context the runtime may stop.**
* **Run producers at no lower priority than the consumer, or schedule cooperatively, or both.**
  Priority inversion is the sharp case, because the usual remedy is unavailable. A low-priority
  producer stopped in the window holds up a high-priority consumer: the textbook shape. But
  there is no lock, so there is no priority-inheritance protocol to enable. Nothing in the
  structure can be handed a priority. The mitigation must be arranged outside the algorithm, or
  it does not exist.
* **Read "lock-free" as the loss of the inversion remedy, not as immunity to inversion.** The
  label reliably reads as "immune to inversion". Here it is the opposite: it removes the
  mechanism that would have solved it.
* **Give producers a priority and an affinity that bound how long they can be off-core, and
  state the bound.**
* **Where the reader has a hard deadline, prefer a structure whose publication is a single
  release store, and pay for it in capacity.** One such shape is a bounded slot array with a
  sequence counter, as in Vyukov's own bounded MPMC queue. An unbounded queue with a two-store
  publication trades a memory bound for a latency bound. Make that trade on purpose.

Failure-mode check: **what can stop this thread between the two stores, and what is the reader's
latency while it is stopped?** Ask it before a two-store publication goes on a path with a
deadline. If the answer names the scheduler or the collector, the deadline is held by neither.

`[R:answer-the-requirement-at-its-layer]` is why none of the remedies above is a library
choice. Each is a priority, an affinity, a threading model or a page residency decision, and
swapping the queue implementation answers none of them.
`[R:no-retry-loop-on-a-contended-path]` is what the window bought, a wait-free producer. This
rule is the invoice.
`[R:transient-state-is-not-a-terminal-state]` is the reader's obligation inside the same window.
Satisfying it is necessary, and does nothing whatever about a writer that has stopped.

## A syscall on a bounded path hands the deadline to the kernel [R:no-syscall-on-a-bounded-path]

> Written for the rust and java audiences.

> Written down from Linux seccomp(2) and vdso(7); a filter run on kernel 6.6.114 with the TSC clocksource -- run 2026-12-23, for what was added that day.

Which calls on a path enter the kernel cannot be read from the source. Nothing about the
spelling distinguishes a syscall from a function call.

A mode switch is the floor, not the cost. On top of it sits whatever the kernel does inside the
call, plus what it evicts: the return comes back to a cache and TLB partly filled with kernel
working set. The floor itself moved within living memory. The Spectre and Meltdown mitigations
(page-table isolation, indirect-branch controls) multiplied the entry and exit cost several
times over. A great deal of latency-sensitive code was measured and written in a world that no
longer exists, and has never been re-measured in this one.

```c
clock_gettime(CLOCK_MONOTONIC, &ts);  // clocksource TSC: vDSO, no syscall
                                      // HPET or acpi_pm: the same call traps
```

* **Know which calls on the path enter the kernel.** The calls that reach it without announcing
  it are the ones to look for, and the bullets below name them.
* **Read the clocksource on the actual machine, rather than assuming it.** `clock_gettime` is
  served from the vDSO, with no syscall, in tens of nanoseconds, only while the clocksource is
  TSC. With the clocksource at HPET or `acpi_pm`, the same call traps, and costs a microsecond or
  more. Read `/sys/devices/system/clocksource/*/current_clocksource`. A timestamp taken per
  message is the commonest way this lands on a hot path.
* **Let a seccomp filter find the calls in a test.** After the warm-up, install a filter on the thread that
  allows only `exit` and kills the process for anything else. Then run the path. The filter must test `arch`
  first. It must kill, and not return an error: with `SECCOMP_RET_ERRNO` a `write` failed and nobody saw it.

  ```text
  passed   arithmetic, clock_gettime(CLOCK_MONOTONIC) with the TSC, an uncontended mutex, malloc(64)
  killed   clock_gettime(CLOCK_THREAD_CPUTIME_ID), malloc(1 MB), write
  ```

  It sees only the branches that ran, and it does not see a page fault.
* **Take the timestamp once and pass it.**
* **Format and hand off a log line; never write from the path.** A log call that formats and
  writes is a write syscall. It blocks if the sink is a pipe or a full buffer. Batch and defer
  logging to another thread.
* **Pre-allocate and pre-fault.** The allocator's fast path is userspace; its slow path is `mmap`
  or `brk`. This is the kernel-side half of `[R:no-allocation-on-the-hot-path]`.
  `[R:allocated-is-not-resident]` is the same trap, reached without any call at all: a page fault
  is a trap into the kernel that no audit of call sites will find.
* **Keep locks uncontended, or remove them.** An uncontended futex-based mutex stays in
  userspace; a contended one enters the kernel to sleep. So the lock's cost is a function of the
  contention, which is a function of load. That is why it is absent from every unloaded
  measurement.
* **Use kernel bypass or busy-polling where the I/O itself is the bound.** Every socket send and
  receive enters the kernel, unless the path is kernel bypass or busy-poll.
* **Move the work off the path, rather than making it cheaper.** The remedies are per-call, and
  that is what most of them mean.

Failure-mode check: **which of the calls on this path enters the kernel, and what did I read to
know that?** If the answer is that it looks like a library call, nothing has been established.
The clock is the one that will be wrong.

## A sampling profiler reports where it was allowed to stop, not where the time went [R:profiler-samples-where-it-can-stop]

> Written for the rust and java audiences.

> Written down from The Java safepoint-bias literature (Nitsan Wakart, Psy-Lob-Saw); async-profiler's rationale for AsyncGetCallTrace over JVMTI stack walks; corrected 2026-12-23 on JDK 25, from a run of one counted loop under four collectors.

A sampling profiler does not interrupt a thread wherever it likes. It stops it where stopping is
legal. On a managed runtime that means a safepoint: a poll the JIT inserted at a method return, or
at a back-edge it could not prove bounded.

```java
for (int i = 0; i < n; i++) sum += a[i];   // counted int loop: no safepoint poll under Parallel or Serial GC
```

A counted `int` loop is exactly the shape the JIT proves bounded. Whether it holds a poll depends on the
collector. G1, ZGC and Shenandoah turn on `UseCountedLoopSafepoints` and stop about every 1000 turns.
Parallel and Serial do not, and a small container gets Serial by default. There a thread inside the loop
cannot be sampled. The sampler waits until it leaves, and attributes the time to whatever runs next.

On JDK 25, `Thread.getStackTrace` looked 200 times at a thread that spent all its time in one 60 ms loop.
Under G1 it named the loop 200 times. Under Parallel it named the caller 200 times, and each look waited
67 ms.

The result is not a blurred picture. It is a picture of a different program. The method consuming
most of the wall clock can appear nowhere in its own profile, while the small method after it
appears to dominate.

* **Before acting on a profile, ask what the profiler was able to sample.** Then assume that
  everything it could not sample is missing from the answer.
* **Do not sample more often or run longer to fix it; change the instrument.** That is the remedy
  people reach for, and it does nothing. The bias is deterministic: the same code is unsamplable
  on every run, so more samples means more samples of the same lie. This is the shape
  `[R:verify-ordering-on-the-weakest-target]` names in a different domain. The defect is not rare
  in the instrument; it is absent from it, and repetition cannot find what the instrument cannot
  represent.
* **Choose the instrument by where it can sample, and name it beside any profile that decides
  something.**
* **On the JVM, a sampler built on `AsyncGetCallTrace` (async-profiler) samples from a signal
  handler.** It takes its sample there rather than at a safepoint, which is the whole reason it exists.
  Hardware PMU sampling via `perf` with a JIT symbol map is the same argument one layer down.
* **JFR samples outside safepoints as well.** It found the same loop under both collectors, and it is in
  the JDK.
* **Print the flag before you argue about it**: `java -XX:+PrintFlagsFinal -version`, with your own options.
* **Treat any profiler that walks stacks through JVMTI or `Thread.getStackTrace` as
  safepoint-biased by construction.** That includes most IDE-bundled and APM profilers. It is not
  useless. It answers a different question than the one being asked of it.
* **Outside a managed runtime, apply the same structure under different names.** A signal-based
  sampler cannot sample where signals are blocked or deferred. An instrumenting profiler changes
  the code it measures, so its inlining decisions differ between the profiled build and the
  shipped one.

Failure-mode check, before believing any profile: **where can this profiler not take a sample, and
what would code living there look like in its output?** It would look like the code that runs
immediately afterwards, which is indistinguishable from a real finding.

`[R:measure-cost-per-task]` is the general form, measure rather than assume. This rule is the case
where measuring is not sufficient, because the measurement itself carries the assumption.

`[R:no-coordinated-omission]` is the sibling in this domain. There the instrument fails to take
samples during the events that matter; here it fails to take them in the code that matters.

## A window between two stores is not a state the reader may act on [R:transient-state-is-not-a-terminal-state]

> Written for the rust and java audiences.

> Written down from Dmitry Vyukov, Intrusive MPSC node-based queue, 1024cores; and grivet/mpsc-queue, a C11 implementation whose poll() splits the window out as MPSC_QUEUE_RETRY.

When a writer publishes in two steps, the reader can see the middle. The Vyukov MPSC enqueue
is an exchange followed by a store. The new node becomes the head first. Only then does the
previous node learn to point at it. Between those two instructions the queue is fully populated
and partly unreachable. A consumer walking from the tail finds a successor link that is still
null. That null means *not yet linked*, not empty. The producer that owns the gap is a handful
of cycles from closing it.

```text
next == null, tail == head   drained            the caller may park
next == null, tail != head   producer mid-push  spin briefly, return "not yet", or both
```

* **Decide what the middle means before writing the read path.** Never let it share a return
  value with a settled state; give it its own.
* **Never answer "empty" from the window; spin, or answer "not yet".** A consumer that returns
  "empty" there has not merely returned early. It converts a few nanoseconds of writer-side latency into
  however long it takes for something else to wake it up. If it parks on that result, the item
  sits in a queue that already contains it.
* **Prevent it now, because it is expensive to find later.** The symptom is an occasional
  multi-millisecond delivery in an otherwise microsecond system. It reproduces under contention
  and vanishes under a debugger.
* **Price the misread at the cost of a wake, not the window's width.** The exchange rate is what
  makes this expensive rather than untidy. Waking a parked thread is a futex into the kernel and
  a scheduler decision that need not be immediate. The thread then restarts with cache, TLB and
  branch predictors belonging to whatever ran in the meantime. That costs single-digit
  microseconds at best, and tens to hundreds under load. An enqueue costs tens of nanoseconds. So
  the misread costs three orders of magnitude more than the entire queue.
* **Design the consumer's behaviour on an empty queue; do not default it.** It is a design
  decision in its own right:
  * Pure spinning gives the lowest and most predictable delivery latency, and costs a whole
    core. On a hyperthreaded sibling it steals issue slots, so an idle spinner can slow the
    producer it is waiting for. Spinning on a core the producer also runs on is worse than
    parking outright.
  * Pure parking costs nothing while idle, and pays the wake on every item.
  * Between them sit spin-then-yield, and spin-briefly-then-park. For spin-briefly-then-park,
    size the spin window to the observed inter-arrival gap. That is usually the right answer
    for bursty arrivals: the burst is served at spin latency, and the quiet period costs nothing.
* **Decide whether spinning is affordable at the machine's layer.** It is a question about the
  machine's core budget and isolation, not about the consumer's code
  (`[R:answer-the-requirement-at-its-layer]`).
* **Spin through "not yet", and park only on "drained".** "Not yet" resolves in nanoseconds.
  "Drained" is the state that might last. A consumer that tells them apart takes the cheap option
  for the one and the expensive option for the other.
* **Distinguish the two cases explicitly.** If the successor is null *and* the tail is the head,
  the queue is genuinely drained. If the successor is null and the tail is not the head, a
  producer is mid-push. Then spin briefly, return a distinct "not yet" answer, or both. Do not
  return the value you return for drained. The caller's correct response differs in each case,
  and a shared return value makes choosing impossible.
* **Name the window in the return type, as `grivet/mpsc-queue` does.** This rule is deliberately
  stronger than the reference implementation. The evidence is that the reference was corrected
  downstream. Vyukov's own `mpscq_pop` reaches exactly this fork, `mpscq_node_t* head =
  self->head; if (tail != head) return 0;`, and returns the same `0` it returns for drained. He
  documents the consequence rather than fixing it, as the algorithm's single listed disadvantage:
  *"Push function is blocking wrt consumer. If producer blocked in (*), then consumer is blocked
  too."* The null is load-bearing and uninformative at the same time. A later C11 implementation
  of the same algorithm, `grivet/mpsc-queue`, splits the return into `MPSC_QUEUE_ITEM`,
  `MPSC_QUEUE_EMPTY` and `MPSC_QUEUE_RETRY`. The third value is this window, given a name. Do that.
* **Use the precise vocabulary, so the window is found in a specification rather than in a
  debugger.** The queue is **serializable but not linearizable**. Insertions are consistently
  ordered across producers. But an insertion is two memory transactions, so the state can be
  found inconsistent *within* the series. The consumer is **obstruction-free, not wait-free**: its
  progress depends on another thread's. The headline "wait-free producers" conceals that
  asymmetry.
* **Apply the same remedy wherever a commit is not a single instruction**: a two-phase update, a
  length written after a payload, a version counter bumped after the data it protects. The
  general form is a reader acting on a state the writer never intended to publish. Make the
  intermediate state nameable, then refuse to let it alias a terminal one.

Failure-mode check, for any structure whose publication is more than one store: **what does a
reader see between them, and which of my return values is it currently sharing?**

`[R:no-sentinel-values]` in a concurrent setting: "empty" and "a writer is in the window" are two
states, and collapsing them into one null is exactly the sentinel that rule forbids.

## Memory ordering is verified on the weakest architecture it ships to [R:verify-ordering-on-the-weakest-target]

> Written for the rust and java audiences.

> Written down from Commits crossbeam b66094e; mimalloc 5c2ca7d2, 98d2fcea, 1d7e5875; tokio d4fb4bb9 -- read 2026-12-23, for what was added that day; extended from commits dpdk cd02f9c247; tokio-uring 13f7409, read 2026-12-23; loom 0.7.3 failed the relaxed form of the example and passed the release form, 2026-12-23.

State the weakest memory model the binary will run under, and verify the ordering there, not on
the machine the code was written on.

x86 is total-store-order. Loads are not reordered with loads, and stores are not reordered with
stores. An ordinary access already carries most of what release-acquire asks for. So a missing
acquire on the consumer side of a queue, or a relaxed store where a release was needed, is not an
intermittent bug on that hardware. The processor does not reorder what the code got wrong. Every
run passes, the stress test passes, and the loop runs overnight and passes. On aarch64 (a laptop,
a cloud instance, an embedded target) the same source reorders. The queue then hands out a node
whose contents are not yet visible.

```rust
node.value.store(v, Relaxed);
ready.store(true, Relaxed);   // wrong: x86 hardware hides it, the compiler and aarch64 may reorder it

node.value.store(v, Relaxed);
ready.store(true, Release);   // pairs with the Acquire load of `ready` in pop()
```

* **Get the ordering right for the compiler as well as the processor.** There are two reorderers,
  and only one of them is the processor. A relaxed access where an acquire was needed licenses
  the *compiler* to move other accesses across it. The compiler is the same compiler on every
  target. So x86 is not a safe platform for a wrong ordering. It is a platform on which one of the
  two mechanisms cannot expose it.
* **Expect a wrong ordering on x86 to fail rarely, not never.** The hardware half of the defect is
  absent there, and the software half is not. That is why the failure on x86 is rare and confusing
  rather than impossible. The correct ordering is what makes both reorderers behave. The
  architecture only decides which one catches you.
* **Read "we have never seen it in production" as evidence about one build, not about the
  ordering.** It tells you the optimiser's mood on a particular build.
* **Treat a pass on a strongly-ordered machine as a pass on a stand-in.** The test exercised a
  stand-in whose hardware guarantees are strictly stronger than the real one's. So a pass carries little information
  about the case that matters.
* **Hold the ordering by an argument and a tool, never by a green test on one machine.** The usual
  defence against an untestable property is to run it more. Here that buys almost nothing.
  Repetition on TSO samples the same hardware guarantee every time. It varies only the compiler's
  choices, which are fixed for a given build.
* **Name the pairing at the point of use.** Every release has a named acquire that reads it, and
  the comment says which. An ordering with no partner is either a mistake or a relaxed access that
  has not admitted it.
* **Suspect every plain read of a flag that means "the pointer is ready"**, in debug and statistics code
  too. ThreadSanitizer found a missing release in crossbeam, and mimalloc repaired three such reads in
  one week, none of them on the fast path.
* **A branch does not order two reads.** "Read the index, compare it, then read the data" lets the data be read
  first on aarch64. The index needs an acquire. DPDK had this in its receive path (cd02f9c247), and the
  repair adds no instruction on x86.
* **Run the model checker or the race detector rather than the program.** Use `loom` in Rust,
  `jcstress` on the JVM, TSAN under the C++ model. These explore the orderings the hardware is
  permitted to produce, rather than the one it happened to produce.
* **Where the target is known, build and run the test suite on it.** An aarch64 CI runner is
  ordinary infrastructure now. It is the only cheap thing on this list that tests the actual
  machine.

Failure-mode check, before accepting any atomic that is not sequentially consistent: **which
architecture would show me this was wrong, and have I run it there?** If the answer is that it
passes locally, the ordering is unverified.

* `[R:verify-through-production-path]` warns about this exact shape, with the production path
  being a processor rather than a wiring channel.
* `[R:guarantee-needs-a-reader]` applies: an ordering that passes only locally is unverified,
  with the unread state being the hardware's.

## The project charter is written to the recreation standard [R:claude-md-recreates-the-project]

Write the project charter so that the project could be rebuilt from it alone. That is the bar,
and it is testable.

```text
Without its why:  Decision: one parser reads the rule files.
With its why:     Decision: one parser reads the rule files.
                  Why: a second parser drifts, and the files then mean two things.
```

* **Test the charter against the bar.** Hand the file to someone with the toolchain and nothing
  else. Ask what they could not reconstruct.
* **Put five things in it.** The purpose, the core design decisions with their reasons, the
  invariants that must never break, the commands to build, run and test, and pointers to the
  other standing documents.
* **Write the reason beside every decision.** The reasons are the part that decays first and
  matters most. A decision recorded without its why is indistinguishable from an accident.
  Its reasons then live only in the head of whoever made it. The next reader then either reverses it or preserves it superstitiously, and both are expensive.
* **On every change that touches design, ask whether this file could still recreate the
  project.** Ask it explicitly, as a question rather than a glance. Skipping that check is how the
  standard becomes a lie. It happens not in one edit but in twenty, each individually defensible.
* **Keep the charter to the project layer and nothing else.** Reference domain rules from it;
  never copy them into it.

Failure-mode check: **could this file still recreate the project?**

* `[R:five-files-no-more]`: why domain rules are referenced from the charter, never copied in.
* `[R:guarantee-needs-a-reader]`: a claim the charter makes about an enforcing control is subject
  to it like any other.

## The decisions log records the why and what was rejected, append-only [R:decisions-log-records-rejected-alternatives]

> Partly held by pack-test:decision-names-what-it-rejected where the controls pack is installed; whether the alternative was a real one, and whether every decision was written down is held by this instruction alone, and without the pack so is the whole rule.

Keep an append-only decisions log in the architecture document. Each entry records what was
known when the decision was made.

```text
Date:      <the day it was decided>
Decision:  <what was chosen>
Why:       <the reason, as known that day>
Rejected:  <each alternative considered, and why it lost>
```

* **Give every entry a date, the decision, the why and the alternatives rejected.**
* **Append a new entry; never rewrite an old one to match what was later believed.** The value of
  the log is that it records what was known at the time.
* **Write down the rejected alternatives.** They are the half that gets dropped, and the half
  that pays. A decision with its reason tells the next reader why this path was taken. The
  rejected list tells them why *their* idea was not, and that is the question they actually have.
  Without it, the obvious alternative is re-proposed on a cycle set by staff turnover. Each round
  costs the same argument, with less context than the last.
* **Record the reason for the structure.** Anonymous structure accumulates as sediment. Given a
  module boundary with no recorded reason, a reader must treat it as sacred or as arbitrary.
  Neither is true.
* **Write the entry when the decision is made**, while the alternatives are still in mind.
  Reconstructed later, the rejected list is always the flattering one.
* **Record the decision that surprised you most**, not the one that was easiest to write down.

Failure-mode check: **does this entry say what was rejected, and why?**

`[R:claude-md-recreates-the-project]` applies the same discipline to the charter: what a future
reader cannot reconstruct is exactly what must be written.

## The definition of done runs on every change, and skips are declared [R:definition-of-done-every-change]

> Partly held by pack-test:change-ships-with-its-record + pack-test:closed-item-names-its-artefact where the controls pack is installed; whether the tests and documents that came with the change say the right thing is held by this instruction alone, and without the pack so is the whole rule.

A change is done only when five checks pass, in order:

1. **Ship the code and its enforcing artefact together.** The type, property or test that locks
   the new behaviour goes in the same change. Never defer it to "tests later". Later is a
   different change, made by someone with less context, competing against new work.
2. **Run the regression pass.** Re-read the behaviour contract, and *run* the enforcing artefacts
   of every feature this change could plausibly touch. A fix that breaks another documented
   feature is not a fix. This check makes the contract protective rather than descriptive.
3. **Update the contract**: a new entry with its artefact, or an existing entry's artefact
   revised.
4. **Sync the charter and the architecture.** Ask explicitly whether the charter could still
   recreate the project, and whether the architecture still describes it. Append any decision
   made to the log, with its why.
5. **Update the open-work list**: clear the done items, and add the work you discovered.

* **State the five results at the end of the task, briefly.** The statement is not ceremony. It
  makes a skipped check visible to the person who can price the skip.
* **When a request conflicts with the discipline, do the request, then declare the skips.** Asked
  to *just patch it quickly*, do the patch. Then say which checks were skipped, and what exposure
  that creates. Never drop the discipline silently, and never block the user with process. The
  skip is the user's call to make. Concealing that it happened is not.
* **Declare a check that does not apply.** Checks 1 and 2 do not apply to every change, and saying
  so is part of doing them. A documentation-only change has no enforcing artefact to ship.
  Declaring a check inapplicable is honest. Quietly omitting it and reporting five greens is the
  failure this rule names.

Failure-mode check: **does the closing statement give all five results, with each skip and each
inapplicable check named?**

## Every feature-ledger entry names the artefact that enforces it, or declares itself exposed [R:features-ledger-names-its-artefact]

> Partly held by pack-test:ledger-artefact-is-real where the controls pack is installed; whether every feature has a row, and whether its artefact can see the failure is held by this instruction alone, and without the pack so is the whole rule.

Every entry in the behaviour contract names the artefact that enforces it, or declares itself
exposed.

```markdown
### Widgets parse
What: a widget is parsed once.
**Enforced by:** `widget::parse` tests, run by `cargo test --workspace`.

### Gizmos render
What: a gizmo renders in colour.
NOTHING YET, exposed; carried in TODO.md.
```

* **Name the enforcing artefact in every entry.** It is the type that makes violation
  unrepresentable, the property test that covers the space, or the named unit test that pins the
  case. No entry goes without one.
* **If a feature genuinely cannot be enforced yet, say so in those words: exposed, nothing yet.**
  The gap goes to the open-work list until it closes. That is not a failure of the ledger; it is
  the ledger working. A row must never read like a guarantee because it is written in the same
  voice as the rows beside it.
* **Prefer the artefact highest in the hierarchy that can hold the guarantee.** A type beats a
  property test, and a property test beats a unit test.
* **Name an artefact that exercises the wired behaviour, not the component alone.** A type's own
  unit tests prove the type works. They say nothing about whether anything produces or consumes
  it. `[R:wired-artifact]` is the sharp edge here.
* **Record the invocation, not only the artefact.** A test that exists and is never run is
  enforcement on paper. Name the command. The command named must be the one the pipeline actually
  takes.
* **Watch for a gate whose green invocation needs a flag.** Such a gate teaches every reader that
  the default is noisy. That is how a control decays into
  decoration.

Failure-mode check: **for each entry, which artefact holds it, and which command runs that
artefact?**

`[R:definition-of-done-every-change]`: the ledger is load-bearing only if it is read before every
change, and that is why it is that rule's second check rather than a courtesy.

## A project carries five standing documents, and resists a sixth [R:five-files-no-more]

> Partly enforced by gate:five-root-documents; documents sprawling below the root, documents not named .md, and every repository that does not run the gate is held by this instruction alone.

A project keeps exactly five standing documents, each with one job:

- `CLAUDE.md`: the recreation standard. Purpose, design decisions with their *why*, invariants,
  build and test commands.
- `ARCHITECTURE.md`: modules, data flow, perimeter, and an append-only decisions log.
- `FEATURES.md`: the regression ledger, every entry naming the artefact that enforces it.
- `TODO.md`: open work, including every unenforced gap the ledger declares.
- `README.md`: the public face, and the only one of the five written for outsiders.

* **Write the other four for the maintainer and the machine.**
* **Resist the sixth.** Every resident document taxes attention on the others. The documents
  that matter most pay the tax, because they are the longest.
* **Put new standing knowledge into one of the five**, or into a domain rule if it generalises
  past this project. Never put it into a new file, however tidy creating one feels at the time.
* **Kill the two failure classes the set exists for: staleness and unenforced guarantees.**
  A file that claims completeness and has drifted is a confident lie. Confident stale context is read and acted on. A documented feature
  with no executable check is shipped, and is inert. Both are worse than no document at all,
  because both stop people looking.
* **Reference domain rules from the project layer; never duplicate them into it.** A rule stated
  in two places forks and rots, and the copy is always the one someone reads.

Failure-mode check: **does this new knowledge fit into one of the five, or into a domain rule,
before it gets a file of its own?**

## Put the condition, goal or place before the instruction it governs [R:a-condition-comes-before-its-instruction]

> Partly held by lint:vale:House.ConditionFirst where the controls pack is installed; whether a condition that comes in a later sentence, or after an unlisted verb, is put first is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Google developer documentation style guide, Sentence structure and Procedures; digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Avoid exceptions to exceptions -- read 2026-12-21.

```text
Before: Click Delete if you want to delete the entire document.
After:  To delete the entire document, click Delete.

Before: Add the feature flag in Cargo.toml.
After:  In Cargo.toml, add the feature flag.
```

* **Put the "if", "when" or "to" clause first.** A reader it does not concern can then skip the
  instruction.
* **Put the place before the action**: the file, the screen or the shell, then what to do there.
* **One condition per instruction.** An exception that contains an exception is a double negative in
  disguise: write two instructions, or a table with one row per case
  (`[R:say-what-to-do]`).

Failure-mode check: **can a reader this does not apply to tell that before acting on it?**

## State a requirement as a command or with must, never with should [R:a-requirement-says-must]

> Partly enforced by test:tests/house_form.rs::no_emitted_rule_hedges_a_requirement (should, please or simply used as a word in a title or the bold text of an action, in this corpus); a hedge anywhere else in a rule -- the body around the bold text, the error class, an example; the word will, and easy; and every instruction written outside this corpus, which is where the rule is mostly read is held by this instruction alone.

> Written down from Google developer documentation style guide, Word list (should, will, can, simple, easy), Procedures and Tone -- read 2026-12-21.

```text
Before: The helper should return the row count.
After:  Make the helper return the row count.     (or: The helper must return the row count.)

Before: Please simply run the migration first.
After:  Run the migration first.
```

* **Write a requirement as a command, or with "must".** Either one tells the reader there is no
  choice.
* **Use "can" only for a real choice**: permission, ability, or a step the reader may skip.
* **Drop "should".** It does not say whether the reader may skip the step.
* **Describe what happens in the present tense**, not with "will": "The build fails", not "The
  build will fail".
* **Leave out "please", "simply" and "easy".** They add no instruction, and "easy" tells a reader
  who is stuck that the fault is theirs.

Failure-mode check: **from the verb alone, can the reader tell whether this is required, allowed or
forbidden?**

## Show the claim in a short example that ran, before explaining it [R:an-example-carries-the-claim]

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use examples; Google developer documentation style guide, Code samples; and this library's house form, rules/ at commit 20920cc, where the shell and SQL examples were run before they were written -- read 2026-12-21.

```js
for (var i = 0; i < 3; i++) later.push(() => i);   // 3, 3, 3: one variable
for (let i = 0; i < 3; i++) later.push(() => i);   // 0, 1, 2: a new one each time
```

* **Show the smallest case that fails, and beside it the one that works.** Put the result on the
  line, as a comment.
* **Quote a result only if it ran**, and say on what. A result written from memory is what the
  writer expects, not what happens.
* **Introduce the example**: with the title, or a sentence just above it.
* **Mark what is left out with a comment in the language**, not with "..." or an ellipsis.
* **Keep its lines to 80 characters**, so it reads without scrolling.

Failure-mode check: **does the page show the case that fails, and did that case run?**

## Give each sentence one idea, and each paragraph one point [R:one-idea-per-sentence]

> Partly held by lint:vale:House.OneIdea where the controls pack is installed; whether a sentence of 30 words or less joins several ideas is held by this instruction alone, and without the pack so is the whole rule.

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Write short sentences, and Paragraphs; Google developer documentation style guide, Lists -- read 2026-12-21.

```text
Before: A check that is right, whose verdict arrives whole, and that changes nothing is read
        once out of novelty and never again -- and the condition it reports then degrades
        quietly behind a line of text that says it is degrading.                  (40 words)
After:  A correct check that changes nothing is read once, then ignored. Meanwhile the
        condition it reports gets worse.                                      (11 and 7 words)
```

* **Split at "and", "which", "so" and a dash.** Each is where one idea ends and the next begins.
  Make each part the subject of its own sentence.
* **Keep a paragraph under 150 words**, in three to eight sentences, and never over 250. These are
  the numbers in digital.gov's plain language guide.
* **Count ideas, not words.** A sentence that lists three short items reads fine. Length is a
  reason to look, not a verdict.
* **Turn parallel ideas into a list.** Number it when the order matters, use bullets when it does
  not, and introduce it with a full sentence.

Failure-mode check: **how many things does this sentence ask the reader to hold at once?**

## Say what to do, not only what to avoid [R:say-what-to-do]

> Partly held by lint:vale:House.SayWhatToDo where the controls pack is installed; whether a single negative hides what is allowed is held by this instruction alone, and without the pack so is the whole rule.

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use positive language, Avoid double negatives, and Avoid exceptions to exceptions -- read 2026-12-21.

```text
Before: Do not merge unless the build is not red.
After:  Merge only if the build is green.

Before: No fewer than two reviewers.
After:  At least two reviewers.
```

* **Lead with the action that is right.** A reader acts on what the sentence tells them to do. A
  negative leaves them to work out the positive.
* **Replace double negatives**: "at least" for "no fewer than", "only if" for "not ... unless".
* **Rewrite an exception to an exception** as separate positive cases, or as a table with one row per
  case.
* **Keep "never" for a hard line, and give the replacement beside it**: "Never splice a value into
  SQL; bind it." A rule about a mistake needs one negative. It rarely needs three.

Failure-mode check: **after one reading, can the reader say what to do, and not only what to avoid?**

## Put the action first and the reason after it [R:the-action-comes-before-the-reason]

> Written down from Google developer documentation style guide, Procedures; and this library's house form, the SQL, shell and JavaScript sets in rules/ at commit 20920cc -- read 2026-12-21.

```text
Before: Pages are supplied lazily, and the first write to each one traps into the kernel,
        so on a path with a deadline, write to every page at startup.
After:  At startup, write to every page the path will use. The first write to a page traps
        into the kernel, and on a path with a deadline that trap is the delay.
```

* **Open with what to do.** The first sentence of a step, an instruction or a reply is the action. A reader
  who stops there still knows what to do.
* **Give the reason next, in its own sentence.** Google's example: "Store the private key in a
  secure location. You need it later."
* **In a rule, the title and the bold text carry the actions.** The body may open with a
  sentence or two about the behaviour. The reader has already met the action, in the title.
* **Put a condition before the action** when it decides whether the action applies
  (`[R:a-condition-comes-before-its-instruction]`). It is the one thing that goes first.

Failure-mode check: **if the reader stops after the first sentence, do they know what to do?**

## Make the actor the subject and the action the verb [R:the-verb-names-the-action]

> Written down from digital.gov Plain language guide, Writing (the current adaptation of the Federal Plain Language Guidelines; the 2011 PDF now redirects to it), Use the active voice, Avoid hidden verbs, and Use the present tense; Google developer documentation style guide, Voice -- read 2026-12-21.

```text
Before: Verification of the allowlist is performed by the end-to-end tests.
After:  The end-to-end tests verify the allowlist.

Before: A decision must be made about the retry budget before deployment.
After:  Before you deploy, decide the retry budget.
```

* **Make the one who acts the subject**, and what they do the verb. In an instruction the subject
  is the reader, so write the command.
* **Turn hidden verbs back into verbs**: "make a decision" is "decide", "perform validation of" is
  "validate", "conduct an analysis of" is "analyse".
* **Write in the present tense** unless accuracy needs another.
* **Use the passive when the actor does not matter**: to put the object first ("The file is saved."),
  or when nobody needs to know who acted ("The database was purged in January.").

Failure-mode check: **who does what in this sentence, and are they its subject and its verb?**

## Crossing the PyO3 boundary costs a call and a conversion: cross with batches, not elements [R:a-boundary-crossing-is-not-free]

> Written for the rust and python audiences.

> Partly held by lint:typed:native-call-per-element + lint:binding-lint:copied-buffer where the controls pack is installed; a crossing that copies strings, dicts or a returned list, and whether the call was measured from Python is held by this instruction alone, and without the pack so is the whole rule.

An extension is fast where Rust runs for a long time per crossing. Every call pays for
argument parsing, for converting each argument, and for converting the result — and the
conversions are copies. Extracting a `Vec<f64>` from a list visits and converts every element;
a `String` from a `str` copies the bytes; returning a `Vec<T>` builds a new list of new Python
objects.

```python
total = sum(rust_score(x) for x in items)   # N crossings, N conversions
total = rust_score_all(items)               # one crossing; the loop runs in Rust
```

* **Move the loop across the boundary, not the loop body.** The exposed function takes the
  collection and iterates in Rust.
* **Share numeric buffers instead of copying them.** Accept a NumPy array through the `numpy`
  crate's read-only array view, or a buffer object, and read it in place; a `Vec<f64>`
  parameter copies the array on every call.
* **Keep long-lived state on the Rust side.** A `#[pyclass]` holding a parsed index or model,
  built once, answers queries that cross with small arguments; a free function re-sent the
  whole dataset converts it every time.
* **Measure end to end, through Python**: the call as Python makes it, at realistic sizes,
  against the pure-Python or NumPy baseline. A `cargo bench` of the kernel omits the cost this
  rule is about (`[R:a-measurement-matches-the-regime-it-reports]`).

Failure-mode check: **per crossing, how much work runs in Rust compared with what is converted
on the way in and on the way out?**

## Check for signals in a long Rust call [R:a-long-rust-call-answers-ctrl-c]

> Written for the rust and python audiences.

> Written down from Commits polars f826c32da, ba37f1154; datafusion-python dc0d35a; redb fffa5fa; slint a47a293e; sail 7a80fc6b; and the design of watchfiles 5f6b76b -- read 2026-12-23.

Python's signal handler only sets a flag. The exception is raised when the main thread runs Python code again,
and inside Rust it does not.

```rust
py.detach(|| RT.block_on(async {
    tokio::pin!(job);
    loop {
        match tokio::time::timeout(Duration::from_millis(100), &mut job).await {
            Ok(v) => return Ok(v),
            Err(_) => Python::attach(|py| py.check_signals())?,   // Err(KeyboardInterrupt)
        }
    }
}))
```

With Ctrl-C after 0.3 seconds of a 3 second call, this one stopped after 0.3. A call without the check
stopped after 3.0, attached or detached. `Python::detach` alone does not help.

* **Call `py.check_signals()?` in every loop that can run for a second**, about ten times a second and not on
  each item.
* **Wait in slices.** One `block_on` or `recv` without a limit cannot look at the flag.
* **Return the error as it is.** It is `KeyboardInterrupt`, or what the user's own handler raised.
* **Stop the work as well.** Drop the future or set a flag for the workers. Otherwise it goes on unseen.
* **Check on the main thread.** On another thread `check_signals` does nothing: the worker ran to its end.
* **Test it**: send the process SIGINT during the call and measure. In a shell's background job SIGINT is
  ignored, so set `signal.default_int_handler` first.

Failure-mode check: **if the user presses Ctrl-C one second into this call, when does it stop?**

Letting other threads run is `[R:detach-from-the-interpreter-for-long-rust-work]`.

## A panic in a PyO3 function is a bug, never an error path: return PyResult [R:a-panic-never-crosses-into-python]

> Written for the rust and python audiences.

> Partly held by lint:clippy::unwrap_used + lint:clippy::indexing_slicing + pack-property:extension::never_panics where the controls pack is installed; a panic inside a crate or std that the generated values did not reach is held by this instruction alone, and without the pack so is the whole rule.

> Written down from pyo3 0.30.1 API documentation, PanicException, https://docs.rs/pyo3/latest/pyo3/panic/struct.PanicException.html -- read 2026-12-12; extended from commits pydantic-core ea443ba; rpds cfdf53b, read 2026-12-23.

PyO3 catches a panic at the boundary and raises `pyo3_runtime.PanicException`. Its
documentation says why it is shaped that way: like `SystemExit`, it derives from
`BaseException` "so that it will typically propagate all the way through the stack and cause
the Python interpreter to exit". That is the right design for a bug and the wrong one for
input. The Python caller's `except Exception` — the boundary handler in a web worker, a task
runner, a notebook cell — does not catch it, and Python code that catches `BaseException` to
survive it also catches `KeyboardInterrupt` and cancellation
(`[R:catch-only-what-you-can-handle]`).

So every function exposed with `#[pyfunction]` or `#[pymethods]` that can fail returns
`PyResult<T>`, and every condition a caller can cause is an `Err`, never a panic:

```rust
#[pyfunction]
fn parse_port(s: &str) -> PyResult<u16> {
    s.parse::<u16>()
        .map_err(|_| PortError::new_err(format!("not a port: {s}")))
}
```

* **`unwrap` or `expect` on anything derived from the arguments is a panic the caller
  controls** — `[R:no-unwrap-in-production]`, at a higher price. Indexing with a
  caller-supplied index, narrowing a Python int, arithmetic that overflows in a debug build:
  each needs the checked form and a `?`.
* **A loop over a `PyDict` panics when Python code changes its size.** A callback that inserted a key gave
  `PanicException: dictionary changed size during iteration`. Loop over a copy of the items if anything in the
  body can run Python (pydantic-core ea443ba). A user's `__eq__` can raise as well (rpds cfdf53b).
* **A panic that remains states that the state is impossible**, and its `expect` message
  names the invariant, because that text is all the Python traceback will carry.
* **Do not wrap the body in `catch_unwind` to convert the panic.** That turns a bug into an
  error path and hides it; fix the code that panicked. And if the profile sets
  `panic = "abort"`, there is no `PanicException` at all: the interpreter process dies.

* **Let clippy hold it in the binding crate**: deny `unwrap_used`, `expect_used`, `panic`,
  `indexing_slicing` and `arithmetic_side_effects`. A panic inside a crate you call stays possible. A
  property test that passes arbitrary values and catches only `Exception` finds that one.

Failure-mode check, for every exposed function: **which argument values make this panic, and
what does a Python `except Exception` around the call see?**

## A pyclass moves Rust's borrow check to runtime: keep borrows short, and prefer frozen [R:a-pyclass-borrow-is-checked-at-runtime]

> Written for the rust and python audiences.

> Held by lint:binding-lint:pyclass-not-frozen where the controls pack is installed; elsewhere by this instruction alone.

> Written down from PyO3 user guide, Python classes and Free-threading, https://pyo3.rs/main/class.html and https://pyo3.rs/main/free-threading.html -- read 2026-12-12.

Python can hold any number of references to a `#[pyclass]` instance, so PyO3 cannot prove
exclusivity at compile time. It checks borrows at runtime, "using a scheme very similar to
`std::cell::RefCell<T>`": a `&mut self` method holds an exclusive borrow for its duration, and
any other borrow of the same object meanwhile fails. Python sees
`RuntimeError: Already mutably borrowed` when it reads, and `Already borrowed` when it calls another
`&mut self` method; on some paths PyO3 panics instead.

```rust
#[pymethods]
impl Pipeline {
    fn run(&mut self, py: Python<'_>, on_step: Py<PyAny>) -> PyResult<()> {
        for step in &mut self.steps {
            step.advance();
            on_step.call0(py)?;   // callback reads pipeline.status: Already mutably borrowed
        }
        Ok(())
    }
}
```

* **`#[pyclass(frozen)]` is the default for anything that can be frozen.** It forbids mutable
  borrows and removes the borrow-flag overhead, and a frozen `Sync` class can be read through
  `Py::get` without attaching. This is `[R:a-value-type-is-frozen-and-validated]` on the Rust
  side of the boundary.
* **Where state must change, narrow the mutation**: a frozen class with interior mutability —
  a `Mutex` or atomics — around exactly the fields that change, so the exclusive section is
  visible in the code and as short as the lock.
* **Never hold a mutable borrow across a call into Python** — a callback, a Python `__eq__` on
  a key, iteration over a Python object. Copy out what the call needs, release the borrow,
  call, then borrow again.
* **Free-threaded Python makes the conflict reachable from plain threads.** PyO3's
  free-threading guide warns of more opportunities to trigger these errors without a GIL; since
  0.23 a `#[pyclass]` must be `Sync`, and a mutable one shared across threads needs explicit
  locking. Four threads that called one short `&mut self` method 800,000 times got no error on 3.14, and
  31,889 on 3.14t. With the GIL it still happens if the method detaches while it holds the borrow.

Failure-mode check, for every `&mut self` method and `PyRefMut`: **what Python code can run
while this borrow is held, and can that code reach this object?**

## A pyclass that holds Python objects implements __traverse__ and __clear__ [R:a-pyclass-holding-python-objects-traverses-them]

> Written for the rust and python audiences.

> Partly held by lint:binding-lint:python-field-untraversed + pack-test:extension::is_collected where the controls pack is installed; a field whose type is in another crate, in a class that the test does not list is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PyO3 user guide, Garbage Collector Integration, https://pyo3.rs/main/class/protocols.html -- read 2026-12-12.

CPython frees most objects by reference counting and finds the rest — cycles — with a
collector that walks the references each container reports. A `#[pyclass]` reports nothing
unless it says what it holds. A `Py<PyAny>` field is an owned strong reference the walk cannot
see, so a cycle through it is never found and never broken.

The cycle is easy to make by accident: an object stores a Python callback, and the callback is
a bound method or closure that refers back to the object.

```rust
#[pyclass]
struct Emitter { handlers: Vec<Py<PyAny>> }

#[pymethods]
impl Emitter {
    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        for h in &self.handlers {
            visit.call(h)?;
        }
        Ok(())
    }

    fn __clear__(&mut self) {
        self.handlers.clear();
    }
}
```

* **`__traverse__` visits every Python reference the struct owns**, inside `Option`, `Vec` and
  maps too, and does nothing else: it only calls `visit.call`. It must not run Python code or
  create Python objects, and PyO3 panics if it tries to attach to the interpreter there.
* **`__clear__` drops those references**, which is how the collector breaks a cycle once it
  has found one. A `frozen` class (`[R:a-pyclass-borrow-is-checked-at-runtime]`) takes `&self` there: keep the
  references in a `Mutex`, use `try_lock` in both methods, and drop them after the lock is free.
* **Prefer not to hold Python objects at all.** A struct that stores Rust data and receives
  callbacks as arguments per call creates no cycle. Hold a `Py<T>` when the lifetime genuinely
  needs it, and add both methods in the same change as the field.

Failure-mode check, for every `Py<T>` field: **if the object this points to refers back to the
struct, who finds the cycle?**

## Give a pyclass its module name and a way to be pickled [R:a-pyclass-says-how-it-pickles]

> Written for the rust and python audiences.

> Written down from Commits safetensors fc64639; pydantic-core f499c73; polars 0a123e56e; rpds e1e9b24; delta-rs ea570609; opendal 73bbb8591; tokenizers ea0e39f -- read 2026-12-23.

A `#[pyclass]` cannot be pickled or copied until you say how, and it calls itself `builtins.Name` until you
name its module.

```rust
#[pyclass(module = "ext")]
struct Named { x: u32 }

#[pymethods]
impl Named {
    #[new]
    fn new(x: u32) -> Self { Named { x } }
    fn __getnewargs__(&self) -> (u32,) { (self.x,) }
}
```

Without either: `TypeError: cannot pickle 'builtins.Plain' object`, and `copy.copy` fails too. With
`__getnewargs__` and no `module`: `PicklingError`, `it's not found as builtins.Unnamed`.

* **Write `module = "..."` on every class**, with the path a user imports it from.
* **Give `create_exception!` the same path.** With a wrong one, a process pool raised
  `No module named 'wrong_name'` in the parent, and the worker's error was lost.
* **Add `__getnewargs__` when `#[new]` takes the state**, and `__reduce__` when it does not.
* **Pickle the source, not what was built from it.** tokenizers pickled a compiled form, and the copy
  encoded text in another way (ea0e39f).
* **If a class must not travel, say so** with a `__reduce__` that raises and names the reason.
* **Test it through Python**: `pickle.loads(pickle.dumps(x)) == x`, and `copy.copy(x)`, for every class and
  every exception.

Failure-mode check: **can this object, and each error it raises, come back from a process pool?**

Python's own exceptions are `[R:an-exception-survives-pickling]`.

## Each Rust error variant maps to a named Python exception type, never to a message string [R:a-rust-error-maps-to-a-python-exception-type]

> Written for the rust and python audiences.

> Partly held by lint:binding-lint:error-as-text + lint:binding-lint:variants-share-an-exception + compiler:E0004 where the controls pack is installed; a sentence as the only content of KeyError, TypeError or another named exception is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PyO3 user guide, Python exceptions, https://pyo3.rs/main/exception.html -- read 2026-12-12; extended from commits vortex b34597ed6; polars cf06354f5; pydantic-core 1a17d42, read 2026-12-23.

The Rust side carries its failures as an enum with fields (`[R:errors-name-what-failed]`); the
Python side should receive the same distinctions as exception types
(`[R:catch-only-what-you-can-handle]`). Flattening one into a string at the boundary throws
away exactly the information both disciplines were built to keep.

```rust
create_exception!(mylib, MyLibError, PyException);
create_exception!(mylib, PortOutOfRange, MyLibError);

impl From<ConfigError> for PyErr {
    fn from(e: ConfigError) -> PyErr {
        match e {
            ConfigError::PortOutOfRange { port } => PortOutOfRange::new_err(port),
            ConfigError::Io(err) => err.into(),
        }
    }
}
```

* **One base exception per module**, created with `create_exception!` and added to the
  module, so a caller can catch everything the library raises with one `except` and nothing
  else.
* **A subclass per condition the caller can act on**, mirroring the enum's variants. The
  `match` in the `From` impl is exhaustive, so a variant added later does not compile until it
  is mapped: the conversion stays complete by construction
  (`[R:make-illegal-states-unrepresentable]`).
* **Built-in types where the meaning is built in**: a wrong argument type is `TypeError`, a
  value out of range `ValueError` or a subclass of it, an I/O failure the `OSError` family —
  PyO3 already converts `std::io::Error` that way.
* **Carry the values, not only a sentence.** The argument to `new_err` becomes the
  exception's `args`; put the offending value there, so Python can read it without parsing.
* **An exception from a Python callback goes back as it came.** Give the enum a variant that holds the
  `PyErr`. After `PyRuntimeError::new_err(e.to_string())` a `KeyboardInterrupt` raised in the callback was an
  ordinary `RuntimeError` that `except Exception` caught. To add context, make a new error and call
  `set_cause(py, Some(e))`: the `ZeroDivisionError` was then its `__cause__`.
* With `From<MyError> for PyErr` in place, `?` converts at the boundary: exposed functions
  return `PyResult<T>` while the core keeps returning `Result<T, MyError>` and never mentions
  Python (`[R:parse-python-input-at-the-pyo3-boundary]`).

Failure-mode check: **can a Python caller handle this failure differently from that one
without reading the message?**

## Check the process id before using a Rust thread pool or runtime from Python [R:a-rust-thread-pool-does-not-survive-a-fork]

> Written for the rust and python audiences.

> Written down from Commits tokenizers 04a7c15; opendal a0323fd9c; temporal sdk-python ceb70588; obstore 71e873a -- read 2026-12-23.

A static runtime is copied by `fork`, and its threads are not. The child holds a pool that nobody serves.

```rust
static OWNER: OnceLock<u32> = OnceLock::new();

fn runtime() -> PyResult<&'static Runtime> {
    let owner = *OWNER.get_or_init(std::process::id);
    if owner != std::process::id() {
        return Err(PyRuntimeError::new_err(format!(
            "ext started its threads in process {owner}; use the spawn start method")));
    }
    Ok(&RT)                      // a LazyLock<Runtime>
}
```

Without the check, the child hung for ever once the parent had used the pool, with tokio and with rayon. If
the parent had not used it, the child worked. So a test that forks first finds nothing. This ran on Linux
with Python 3.14.4 and pyo3 0.30.1.

* **Compare the process id before each use**, and raise a Python exception that names the way out.
* **Raise, do not panic.** obstore's check panics, and `except Exception` does not catch that
  (`[R:a-panic-never-crosses-into-python]`).
* **If the child must work, give it a new pool** or do the work on the calling thread. tokenizers lets the
  child encode on one thread.
* **Reach every lock in the child with `try_lock`** when a worker of the parent may have held it.
* **Start nothing at import.** A pool made at import is lost to every child.
* **Test it with `multiprocessing.get_context("fork")`**, after one call in the parent, and with a time limit.
  Since Python 3.14 the default on Linux is `forkserver`, which hides the fault.

Failure-mode check: **if the parent has called this once and then forks, what does the child's first call do?**

The Python side is `[R:a-forked-child-has-locks-and-no-threads]`.

## Rust work that touches no Python object runs detached from the interpreter [R:detach-from-the-interpreter-for-long-rust-work]

> Written for the rust and python audiences.

> Partly held by lint:binding-lint:core-call-while-attached + compiler:E0277 + pack-test:extension::longest_pause where the controls pack is installed; a long loop written in the binding crate, in a call that the pause test does not list is held by this instruction alone, and without the pack so is the whole rule.

> Written down from pyo3 0.30.1 API documentation, Python::detach and Ungil, https://docs.rs/pyo3/latest/pyo3/marker/struct.Python.html; PyO3 user guide, Parallelism and Migration, https://pyo3.rs/main/parallelism.html -- read 2026-12-12; extended from commits pyo3 e93393c8; polars d426c89bf, read 2026-12-23.

A function called from Python runs attached to the interpreter. On a GIL-enabled build it
holds the GIL, and no other Python thread runs until it returns. Pure-Python threads already
serialise on the GIL (`[R:the-gil-is-not-a-lock]`); moving the work into Rust escapes that only
when the function says so:

```rust
#[pyfunction]
fn checksum(py: Python<'_>, data: Vec<u8>) -> u64 {
    py.detach(move || crc64(&data))   // other Python threads run meanwhile
}
```

`Python::detach` — `allow_threads` before PyO3 0.26, when `with_gil` also became
`Python::attach` — releases the interpreter for the closure and re-attaches on return.

* **Detach for anything long**: CPU work beyond a small fraction of a millisecond, blocking
  file or network I/O, waiting on a channel or a lock
  (`[R:never-block-on-a-rust-lock-while-attached]`).
* **Extract first, detach, convert back after.** Inside the closure there are no Python
  objects. The closure and its result must be `Ungil`, which on stable Rust is the `Send` auto
  trait — imprecise by PyO3's own documentation, and tightened by its `nightly` feature. Design
  for the intent rather than the check: owned Rust data in, owned Rust data out.
* **A thread that outlives the call must not attach while Python is shutting down.** Use
  `Python::try_attach` in background threads and destructors, and drop the work when it returns `None`.
  PyO3 panics on `attach` then (e93393c8), and polars had to stop doing it (d426c89bf).
* **Do not defeat the bound.** Wrapping a Python reference to smuggle it into the closure —
  the documentation notes that a `SendWrapper` slips past the stable check — touches
  interpreter state while detached, which is undefined behaviour waiting for a second thread.

Failure-mode check, for every exposed function: **while this runs, can any other Python thread
make progress — and if not, was that decided?**

## Never wait for a Rust lock, an initialiser or a worker thread while attached to the interpreter [R:never-block-on-a-rust-lock-while-attached]

> Written for the rust and python audiences.

> Partly held by lint:clippy::disallowed_methods[std::sync::Mutex::lock] + lint:clippy::disallowed_types[std::sync::LazyLock] where the controls pack is installed; a wait inside another crate, and a for loop over a channel is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PyO3 user guide, FAQ and Free-threading, https://pyo3.rs/main/faq.html and https://pyo3.rs/main/free-threading.html -- read 2026-12-12; extended from commits qiskit 2440bbb99, a58029e23; Daft 10f1596c5; polars bace552ec, fd4ddde70, 32e7ee9f9, 9398fe91b; obstore 62f8487; vortex cca42a9d3; safetensors 5161af8, read 2026-12-23.

Two locks, two threads, opposite order — the classic deadlock, with the interpreter as one of
the locks. Thread A is attached and takes a Rust lock, or starts a `OnceLock` initialiser.
Inside it calls something that detaches — `Python::import` does — and then needs to
re-attach. Meanwhile thread B attached and is now blocked on A's lock while attached. A cannot
re-attach; B cannot proceed. PyO3's FAQ describes this cycle for `std::sync::OnceLock`,
`LazyLock`, `lazy_static` and `once_cell`.

The interpreter is a lock in a lock hierarchy, and the remedy is ordering:

* **One-time initialisation of anything touching Python uses `PyOnceLock`** (which replaced
  `GILOnceCell` in PyO3 0.26), or `OnceLockExt::get_or_init_py_attached` and
  `OnceExt::call_once_py_attached` for the std types. They detach while waiting, so the
  initialising thread can re-attach.
* **A `Mutex` that may be held while Python code runs is locked with
  `MutexExt::lock_py_attached`**, which detaches while blocked. A plain `lock()` while attached
  is safe only if nothing under the lock can ever reach Python — a claim to write beside it,
  because a later edit will break it silently.
* **Better: hold Rust locks only around Rust work.** Detach first
  (`[R:detach-from-the-interpreter-for-long-rust-work]`), lock, compute, unlock, re-attach. The
  interpreter and the lock are then never held together, and the order question disappears.

Waiting for a pool is the same wait, and it was the fault found most often in the PyO3 projects read
(qiskit, Daft, polars, obstore, vortex). The workers need the interpreter, and the caller keeps it:

```rust
// hangs for ever: the caller is attached while the workers try to attach
(0..n).into_par_iter().map(|i| Python::attach(|py| f.call1(py, (i,)))).collect()

// works: detach around the whole parallel part
py.detach(|| (0..n).into_par_iter().map(|i| Python::attach(|py| f.call1(py, (i,)))).collect())
```

* **Detach around every `par_iter`, `block_on`, `join` and `recv`** whose work can reach Python, also through
  a callback or a logger. This hung with rayon on Python 3.14.4 and pyo3 0.30.1.

A free-threaded build removes the GIL but not attachment, and PyO3's free-threading guide gives
the same tools for the same cycle. There a wait inside the initialiser is harmless, and a garbage
collection is not: it stops every attached thread first. On 3.14t two threads hung for ever in a
`OnceLock` whose initialiser called `gc.collect()`.

clippy holds this rule in the binding crate: list `std::sync::Mutex::lock`, `RwLock::read` and `write`,
`OnceLock::get_or_init`, `Once::call_once`, `Condvar::wait`, `mpsc::Receiver::recv` and `JoinHandle::join`
under `disallowed-methods` in `clippy.toml`, and `LazyLock` under `disallowed-types`.

Failure-mode check, for every lock or lazy initialiser reachable from an exposed function:
**can the code holding it reach a Python call, and is anyone attached while waiting for it?**

## Python input is parsed into Rust domain types at the PyO3 signature, and the core never sees the interpreter [R:parse-python-input-at-the-pyo3-boundary]

> Written for the rust and python audiences.

> Partly held by lint:binding-lint:untyped-argument + lint:binding-lint:sentinel-default + lint:binding-lint:core-knows-python where the controls pack is installed; a raw number or text that the body checks, where a domain type belongs is held by this instruction alone, and without the pack so is the whole rule.

`[R:parse-dont-validate]` has its perimeter at the `#[pyfunction]` signature. PyO3 converts
each argument with `FromPyObject` before the body runs and raises `TypeError` when conversion fails,
with the argument's name in the exception's notes (0.30: `while processing 'port'`),
so a signature written in precise types is a parser the caller meets first. The body finishes the job by
turning those values into domain types, once.

```rust
#[pyfunction]
#[pyo3(signature = (name, port=None))]
fn schedule(name: &str, port: Option<u16>) -> PyResult<u64> {
    let job = Job::new(JobName::parse(name)?, port.map(Port::try_from).transpose()?);
    Ok(core::schedule(job)?.get())          // errors convert through From<_> for PyErr
}
```

* **Two layers.** A thin binding module — the `#[pyfunction]`s, conversions and exception
  mapping — over a core crate or module that never imports `pyo3`. The core is tested by
  the Rust test harness with no interpreter; the binding through Python
  (`[R:test-the-extension-through-python]`). `PyAny` never crosses into the core.
* **The narrowest Rust type is already a parse.** A `u16` argument refuses 70000 with
  `OverflowError`; `&str` refuses `bytes`. Where the error should name the domain rather than
  the bit width, take the wider type and range-check into the newtype
  (`[R:parse-wide-then-range-check]`).
* **A domain type used by many functions implements `FromPyObject` once**, or derives it, so
  every signature names the domain type and no body repeats the conversion.
* **Optional arguments are `Option<T>`** with a `#[pyo3(signature = ...)]` default of `None`
  — never a sentinel default such as `port=0` (`[R:no-sentinel-values]`).
* Accepting `Bound<'_, PyAny>` is justified when the function is genuinely polymorphic over
  Python types; it then tries each accepted type once, at the top, and refuses the rest with a
  `TypeError`.

Failure-mode check: **where is the first line that refuses an ill-typed or out-of-range
argument — and does the core crate depend on `pyo3`?**

## A compiled extension ships type stubs, and the stubs are checked against the built module [R:ship-type-stubs-with-the-extension]

> Written for the rust and python audiences.

> Partly held by pack-property:extension::keeps_its_stub + pack-test:extension::stub_of where the controls pack is installed; the types that a stub written by hand gives to a method is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PyO3 user guide, Features (experimental-inspect), https://pyo3.rs/main/features.html -- read 2026-12-12.

A type checker cannot read a shared library. Without a stub, mypy reports the import once
(`import-untyped`), and pyright reports each name as unknown. The usual answer is to silence that, and
then every name in `mylib` is `Any`, which turns checking off for everything that flows from it
(`[R:a-type-hint-is-checked-or-it-is-a-comment]`). The Rust signatures are precise and the
Python side receives none of that precision.

* **Ship a `.pyi` stub named for the module and a `py.typed` marker (PEP 561) in the wheel**,
  laid out where the build backend packages them; maturin documents the layout for pure
  extension and mixed Rust/Python projects.
* **The stub states the Python view of each Rust signature**: `Option<T>` is `T | None`; a
  `PyResult<T>` return is `T`, with the exceptions named in the docstring because Python's types
  do not carry them; a `#[pyclass(frozen)]`'s attributes are read-only properties.
* **A hand-written stub is a second copy of the interface, and copies drift.** Hold it to the
  module mechanically: `python -m mypy.stubtest mylib` imports the built module and reports a name
  that is missing on either side and a parameter whose name or default differs. Run it in the gate after
  the build. **It does not compare types**, because the module does not state them: a stub that said
  `(s: int) -> list[str]` for a function from `str` to `u16` passed. Only a test that calls each function
  with the types in its stub finds that. PyO3's `experimental-inspect` feature embeds introspection data
  from which the `pyo3-introspection` crate can generate stubs; `maturin build --generate-stubs`
  (tried with maturin 1.17 and PyO3 0.30) writes the stub and `py.typed` into the wheel, so it cannot drift.
  Read it once: `maturin generate-stubs` left out the names made by `create_exception!` and ended the stub
  with a module `__getattr__`, which accepts every name. An exception written as
  `#[pyclass(extends = PyException)]` was in the stub.
* **Type-check the extension's Python tests strictly**, so the stubs are exercised by real
  calls as well as compared with the module.

Failure-mode check: **if a Rust signature changes, what fails before a Python caller finds out
at runtime?**

## An extension is tested by importing the built module from Python, not only by cargo test [R:test-the-extension-through-python]

> Written for the rust and python audiences.

> Partly held by pack-test:extension::Calls + pack-test:extension::is_installed + lint:binding-lint:not-exported where the controls pack is installed; whether a test asserts the result and the exception type of each call is held by this instruction alone, and without the pack so is the whole rule.

> Written down from PyO3 user guide, Building and distribution, FAQ, Features and Migration, https://pyo3.rs/main/building-and-distribution.html -- read 2026-12-12.

`[R:verify-through-production-path]`: the production path of an extension is `import mylib`
in a Python process, through a module built the way it will ship. `cargo test` exercises none
of the code PyO3 generates — argument extraction, the conversion of `Err` into an exception,
`#[pymodule]` registration — and none of the build configuration that produces the library
Python loads.

* **Two layers, two runners.** The Python-free core
  (`[R:parse-python-input-at-the-pyo3-boundary]`) is tested with `cargo test` and property
  tests, with no interpreter. The binding is tested with pytest against the built module —
  `maturin develop`, or the built wheel installed — calling every exposed function, including
  with wrong types and out-of-range values, and asserting the exception *type*
  (`[R:a-rust-error-maps-to-a-python-exception-type]`).
* **Test the artefact you ship.** For a release, build the wheel as the release builds it,
  install it into a clean virtual environment, and run the Python suite there. A module that
  imports from the build tree can still fail from the wheel: a module name that does not match
  `#[pymodule]`, an interpreter version the wheel was not built for, a stub left out.
* **The `extension-module` feature breaks `cargo test` linking**: it stops the binary linking
  to `libpython`, so a test binary fails on undefined Python symbols, as PyO3's FAQ describes.
  Current PyO3 deprecates the feature — maturin 1.9.4 or later, and setuptools-rust 1.12 or
  later, set `PYO3_BUILD_EXTENSION_MODULE` for the build instead — so remove it rather than
  working around the link error.
* **An upgrade to PyO3 0.28 changes a claim the module makes.** From 0.28 a module is treated
  as safe for free-threaded Python unless it declares `#[pymodule(gil_used = true)]`. Run the
  Python suite on a free-threaded interpreter, or declare `gil_used = true` until it has been.

Failure-mode check: **which line of PyO3-generated code did my tests execute — and did they
import the module the way a user will?**

## Refuse True where a number is meant [R:a-bool-passes-as-an-int]

> Written down from Commits redis-py a1788da; synapse a134e626e; pytest 8a9713a81; lancedb 413cdfc8 -- read 2026-12-23.

`bool` is a subclass of `int`, and `True` is 1 in every calculation.

```python
port = json.loads('{"port": true}')["port"]
isinstance(port, int) and 0 < port < 65536      # True
f"{port:d}"                                     # '1'

type(port) is int                               # False
```

* **Test `type(x) is int`** for a value from JSON, YAML or a caller. Or refuse `bool` first, if subclasses of
  `int` are welcome.
* **Ask before you convert.** `int(True)` and `operator.index(True)` both give 1.
* **Order a chain of checks with `bool` before `int`.** `match True: case int():` takes it too.
* **Remember numpy.** `np.bool_` is not a `bool`, so lancedb tests for it by name.
* **Do not mix them as keys.** `{1: "a", True: "b"}` is `{1: "b"}`.
* **In a parser library, look for the strict mode** and send it `true` once to see.
* **Put `True` into the test for every numeric field**, beside the text and the negative number.

Failure-mode check: **what does this field do with `true`?**

Parsing at the edge is `[R:parse-dont-validate]`.

## Do not put lru_cache on a method: the cache holds every instance [R:a-cached-method-keeps-its-instance]

> Partly held by lint:typed:cached-method + lint:typed:cache-holds-argument + lint:typed:endless-cache where the controls pack is installed; whether a key that comes from outside is short enough to keep is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits pytest 614f5394b; poetry dba8df11; pip 24f460085; django c88b304cc2 -- read 2026-12-23.

There is one cache, on the function, and `self` is part of each key. So the cache owns the instance.

```python
class Report:
    @lru_cache(maxsize=128)
    def total(self, column):       # after `del report` and a collection, the report is still alive
        return sum(row[column] for row in self.rows)

    @cached_property
    def total_of_first(self):      # stored on the instance, and freed with it
        return sum(row[0] for row in self.rows)
```

* **For a value without arguments, use `functools.cached_property`.** It is not computed again when the
  fields change, and a class with `__slots__` raises `TypeError` unless `__dict__` is one of them.
* **For a method with arguments, make the cache in `__init__`**: `self.total = lru_cache(128)(self._total)`.
  It dies with the instance, though only the cyclic collector frees that pair.
* **Or cache a module-level function** that takes the values it needs, not `self`.
* **`maxsize` is shared by all instances.** With `maxsize=2` and three objects in turn, each call missed.
* **`self` is compared with `==`.** Two equal instances share one answer, even if other fields differ.
* **Return something nobody can change.** Every caller gets the same object (`[R:a-copy-is-one-level-deep]`).
* **Check the length of a key from outside before the cached call**, not in it. `maxsize` counts entries,
  not bytes.
* **Turn on ruff's `B019`.** It finds `lru_cache` and `cache` on a method.

Failure-mode check: **when the last user of this object lets it go, what still holds it?**

## Cancellation can arrive at any await: leave shared state whole at each one [R:a-cancelled-await-leaves-shared-state-whole]

> Partly held by pack-test:cancel_at_each_await + lint:typed:cancel-reaches-shared-future where the controls pack is installed; a change of shared state in two steps, in a method that no test cancels at each await is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits aiohttp 5c75e63b, 9df7b2bc, 2f710a99, dea24897; cpython a3ea5d29f5, 49c43f7de0; celery 93b5ba0f; redis-py 30bd3cf, be1af1d -- read 2026-12-23; extended from commits redis-py 334cb3b; anyio 031412d, c7b992c; websockets 0ae899c, 8516801; psycopg bf06859d, 534e0cba, read 2026-12-23.

`task.cancel()`, a timeout and a failed sibling in a `TaskGroup` all raise `CancelledError` at the `await`
where the task is waiting. The code after it does not run.

```python
async def send(self, data):
    async with self._lock:
        chunk = await run(self._zip.compress, data)   # cancelled here: the compressor
        self._transport.write(chunk)                  # holds data that was never sent
```

* **Between two changes that belong together, do not `await`.** Compute first, then change everything
  at once.
* **If the steps cannot be split, run them in a task of their own, which also takes the lock**, and wait
  for it with `asyncio.shield`. The caller can go away, and the lock stays held until the work is done.
  Keep a reference to that task (`[R:every-task-has-an-owner]`). If the caller holds the lock instead, the
  cancel releases it while the shielded work still runs.
* **If you cannot finish, mark the object as broken** and close it. A connection whose state is unknown
  must not go back to the pool.
* **Cleanup awaits too, so it can be cancelled as well.** Under `asyncio.shield`, take the reference off
  the object first, then release. Without a shield, take it off only after the release succeeded. In
  redis-py a cancelled `aclose()` left the connection counted as in use for ever, and a cancelled
  `Lock.release()` had forgotten its token while the lock was still held on the server.
* **A task cancelled before its first step runs nothing at all**, not even its `finally`. What must be
  released has to be owned by somebody else until the task has started.
* **Give each waiter its own future.** When several tasks await one bare future, cancelling one task
  cancels it for all.
* **Undo in `finally` or `except BaseException`, then `raise`.** `except Exception` does not see
  `CancelledError`. Swallowing it breaks `timeout` and `TaskGroup`.
* **Report a cancelled job as cancelled.** Celery returned the success shape for a killed task, and the
  message was lost.
* **Test it**: cancel at each `await` in turn, then use the object again. `Task.cancel()` at the n-th
  suspension, on a fresh object for each n, does this in about thirty lines.

Failure-mode check, for each `await` in a method that changes `self`: **if it raised here, could the next
caller still use this object?**

The Rust form is `[R:a-dropped-future-stops-at-its-await]`.

## A closure captures a variable, not its value at the time it was made [R:a-closure-binds-the-name-not-the-value]

> Partly held by lint:ruff:B023 + lint:typed:late-binding where the controls pack is installed; a lambda that a function called from the loop makes from a shared, changing object is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits airflow af0a3770a6; poetry 113f9fa9 -- read 2026-12-23, for what was added that day.

Python closures are late-binding: a nested function looks its free variables up **when it
is called**, in the enclosing scope — and after the loop, the loop variable in that scope
holds only its final value.

```python
handlers = [lambda: print(i) for i in range(3)]
for h in handlers:
    h()                     # 2, 2, 2
```

Nothing raises. Registered button handlers all act on the last button; per-item retries all
retry the last item; tests that build cases in a loop all test one case and all pass.

Bind the value at creation time, explicitly:

* **`functools.partial(handle, item)`** — the clearest, and it carries the argument in its
  repr, so a debugger shows which item each callable holds.
* **A factory function**, `def make(item): return lambda: handle(item)` — a new scope per
  call, so each closure has its own variable.
* **A default argument**, `lambda item=item: handle(item)` — it works, but it adds a
  parameter a caller can override, and it reads as the mistake in
  `[R:a-default-argument-is-evaluated-once]`. Prefer the first two.

The capture is mechanical to find: ruff's `B023` (function uses loop variable) flags it at
the definition.

Failure-mode check, for every function defined inside a loop or comprehension: **when this
runs, which iteration's value will the name hold?** If the answer is "whichever ran last",
bind it now.

## Assignment shares and a copy is shallow: decide which one you mean [R:a-copy-is-one-level-deep]

> Partly held by lint:typed:mutates-argument + lint:typed:shallow-copy-of-nested + lint:typed:repeated-mutable where the controls pack is installed; a plain assignment that was taken for a copy, and a change made one function further down is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tornado 1c0b97a4; aiohttp 35c979be; redis-py 6edf0f8, 273f032 -- read 2026-12-23, for what was added that day.

Assignment never copies in Python; it binds another name to the same object. Every copy the
standard library offers by default — slicing, `list(x)`, `x.copy()`, `dict(x)`,
`copy.copy` — is **shallow**: a new outer container holding the same inner objects.

```python
grid = [[0] * 3] * 3       # one row, referenced three times
grid[0][0] = 1             # [[1, 0, 0], [1, 0, 0], [1, 0, 0]]

base = {"limits": {"max": 10}}
cfg = base.copy()
cfg["limits"]["max"] = 99  # base["limits"]["max"] is now 99 too
```

The type checker holds the first of these: annotate a parameter as `Sequence` or `Mapping`, and
`xs.sort()` or `cfg["a"] = 1` in the body is an error. No public linter
finds `[[0] * n] * m`.

Three disciplines, in order of preference:

* **Do not mutate what you were given.** A function that receives a list returns a new one —
  `sorted(xs)`, not `xs.sort()`; `[*xs, x]`, not `xs.append(x)`. The caller's data is the
  caller's. Where in-place mutation is the point, the name says so and the return is `None`,
  as the standard library's own in-place methods do, so nobody mistakes it for a function.
* **Make shared data immutable**, so the question has no wrong answer: `tuple` over `list`,
  `frozenset` over `set`, `types.MappingProxyType` for a read-only view of a dict, and frozen
  dataclasses for records (`[R:a-value-type-is-frozen-and-validated]`). An object nobody can
  change can be shared freely.
* **When an independent copy is genuinely needed, say how deep.** `copy.deepcopy` for nested
  data; a comprehension, `[[0] * n for _ in range(m)]`, for a grid. A deep copy is not free
  and not always right — it follows every reference, including ones to objects that must
  stay shared, such as a lock, a logger or a connection — so it is a decision, not a reflex.

Failure-mode check, for every value that crosses a function boundary or is "copied": **if
someone mutates an inner object through either name, who else sees the change?**

## A coroutine never makes a blocking call, and every coroutine is awaited [R:a-coroutine-never-blocks-the-loop]

> Partly held by lint:typed:blocks-the-loop + compiler:mypy:unused-coroutine + pack-test:lib.runtime_guards where the controls pack is installed; a long computation in a coroutine that no test runs is held by this instruction alone, and without the pack so is the whole rule.

An event loop is one thread taking turns. A coroutine gives up its turn only at an `await` on
something that actually suspends. Anything else it does — a `time.sleep(1)`, a synchronous
HTTP request, a synchronous driver's query, a parse of a large document — holds the loop for
its whole duration, and every other task waits: health checks miss, timeouts fire late, a
websocket stops answering pings.

```python
async def poll() -> None:
    time.sleep(5)              # every task on the loop stalls for 5 s
    await asyncio.sleep(5)     # suspends; the others run
```

* **Use the async form of every I/O library** — `asyncio.sleep`, an async HTTP client, an
  async database driver. A synchronous client inside `async def` is a blocking call however
  briefly it usually returns.
* **Push unavoidable blocking work off the loop**: `await asyncio.to_thread(fn, *args)`
  (3.9+) for blocking I/O; a process pool through `loop.run_in_executor` for CPU-bound work,
  because a thread does not escape the GIL (`[R:the-gil-is-not-a-lock]`).
* **Never start a loop from inside a coroutine.** `asyncio.run()` or
  `run_until_complete()` called from code already on a running loop raises; async is async
  all the way up (`[R:async-all-the-way]`).

Measure rather than infer: asyncio's debug mode (`PYTHONASYNCIODEBUG=1`) logs every callback
that holds the loop for longer than 100 ms, and ruff's `ASYNC` family flags the known blocking
calls inside `async def`. It does not see a blocking call one function further down, a synchronous
database or Redis client, or a long computation.

The second half is quieter still. `fetch(url)` without `await`, where `fetch` is
`async def`, returns a coroutine object and executes no line of its body. The only signal is
`RuntimeWarning: coroutine 'fetch' was never awaited`, printed when the object is collected —
after the fact and easy to lose in a log. Let the type checker catch it: mypy (`unused-coroutine`) and
pyright (`reportUnusedCoroutine`) both report it by default. mypy's `unused-awaitable`, which you
must enable, adds a dropped task or future.

**In tests, `-W error::RuntimeWarning` alone does not fail anything.** The warning comes while the object
is being destroyed, where an exception cannot be raised: Python prints it and exits 0, and pytest
passes. Set pytest's `filterwarnings = ["error"]`, which also turns its
`PytestUnraisableExceptionWarning` into a failure.

Failure-mode check, for every call inside a coroutine: **does this suspend, or does it hold
the loop until it returns — and is its result awaited?**

## An instant is an aware datetime in UTC, and naive datetimes never meet aware ones [R:a-datetime-carries-its-zone]

> Partly held by type:lib.instant.Instant + lint:ruff:TID251[datetime.datetime] + lint:typed:raw-datetime where the controls pack is installed; a naive value that a library or a database driver returns is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits celery ee90bed1, 2fa4aa28; airflow ae17954591, b2d1d8183d; redis-py 4ed8aba; tornado 88664396 -- read 2026-12-23, for what was added that day.

A naive `datetime` carries no time zone: it is a wall-clock reading with no statement of whose
wall. Python interprets it as **local time** wherever an interpretation is needed —
`.timestamp()`, `.astimezone()` — so its meaning depends on the machine it runs on.

```python
datetime.utcnow().timestamp()          # read as local time: wrong by the UTC offset
datetime.now(timezone.utc).timestamp() # aware: correct on every machine
```

`datetime.utcnow()` and `utcfromtimestamp()` are the trap by name. They return a naive value
holding UTC digits, which every later operation assumes is local; both are deprecated since
3.12 for that reason.

* **Instants are aware, and in UTC**: `datetime.now(timezone.utc)`,
  `datetime.fromtimestamp(ts, tz=timezone.utc)`. Store and transmit them in UTC, or as ISO 8601
  with an explicit offset.
* **Convert to a zone at the edge** — for display, or for a rule that is genuinely local, such
  as an opening time in a named city — with `zoneinfo.ZoneInfo` (3.9+). Do arithmetic in UTC:
  "one day later" across a daylight-saving change is 23 or 25 hours of local time, and which
  of the two was meant is a decision, not an accident of the representation. Python itself adds and
  subtracts wall-clock time when both values have the same `ZoneInfo`, so across that change the
  difference is an hour off the time that passed.
* **Ship the `tzdata` package** with a program that uses `ZoneInfo`. Windows has no zone database, and
  `ZoneInfo("Europe/London")` raises `ZoneInfoNotFoundError` there.
* **Run one test with `TZ` set to a zone that has an offset.** On a UTC machine, and in Britain in
  winter, `utcnow().timestamp()` is right. In New York it was wrong by 18,000 seconds.
* **Parse at the boundary into an aware value, or refuse.** A timestamp string with no offset
  is ambiguous; decide its zone once, attach it, and reject naive values past that point.
  Mixing the two kinds fails only where they meet — `<` raises `TypeError` — and that is often
  a branch tests never reach. `==` does not even fail: a naive and an aware value are never equal.
* **Durations are measured with `time.monotonic()`**, never by subtracting wall-clock
  readings, which jump when the clock is corrected.

ruff's `DTZ` family flags `now()`, `utcnow()`, `fromtimestamp()`, `strptime()`, a constructor without
`tzinfo` and `date.today()`. It says nothing about `fromisoformat()` on a string without an offset,
`combine()` or `.replace(tzinfo=None)`, so the check at the boundary stays yours.

Failure-mode check, for every datetime: **which zone is this in, and where does the value
itself say so?** If only a variable name or a comment says so, the value does not.

## A default argument is evaluated once, so it is never a mutable object or a call [R:a-default-argument-is-evaluated-once]

> Partly held by lint:ruff:B006 + lint:ruff:B008 + lint:typed:shared-default where the controls pack is installed; a default that is a named instance of a mutable class of your own is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits cpython 5a15e73789; starlette f934a65 -- read 2026-12-23, for what was added that day.

A default value is evaluated **once, when the `def` statement executes**, and stored on the
function. Every call that omits the argument receives that same object, so state leaks between
calls, between requests and between tests.

```python
def add_tag(tag, tags=[]):        # one list, created at import
    tags.append(tag)
    return tags

add_tag("a")   # ['a']
add_tag("b")   # ['a', 'b']  -- the first caller's state
```

* **Default to `None` and build the object in the body.** This covers a list, a dict, a set and any
  instance:

```python
def add_tag(tag: str, tags: list[str] | None = None) -> list[str]:
    tags = [] if tags is None else tags
    ...
```

* **Test it with `is None`, not truthiness.** `tags or []` replaces a caller's deliberately empty
  list with a fresh one, so a caller who passed a list to be filled gets back a different object.
* **Never call a function in a default.** `def log(msg, at=datetime.now())` stamps every record with
  the import time. `def f(cfg=load_config())` reads the configuration once, at import, before
  anything could have set it up. A default is a constant; if it is not a constant, it is not a
  default.
* **In a dataclass, write `field(default_factory=list)`.** Dataclasses refuse a default that cannot be
  hashed, such as a list, for exactly this reason. They accept an instance of an ordinary class,
  `cfg: Config = Config()`, and every object then shares it. ruff's `RUF009` finds that one.
* **Turn on ruff's `B006` and `B008`.** They catch a mutable default and a call in a default, at the
  definition. A linter holds this; attention does not.

Failure-mode check, for every default: **is this expression's value the same object on every call,
and is that what I meant?**

`None` here is not a sentinel in the `[R:no-sentinel-values]` sense: `| None` puts the absent case in
the type, and the type checker makes the body handle it. The truthiness half is
`[R:truthiness-is-not-presence]`.

## A forked child inherits locks and sockets but no threads: rebuild them, or do not fork [R:a-forked-child-has-locks-and-no-threads]

> Partly held by lint:ruff:TID251[os.fork] + lint:typed:start-method-not-named + pack-test:lib.runtime_guards where the controls pack is installed; a fork by a library, or with an open connection and no thread is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits redis-py 92371c8, e33e622; celery ef3237d2, 8ef663e8; trio a5bb531f; cpython 3a7df632c9; tornado 2535c7aa -- read 2026-12-23.

`fork` copies the memory and the file descriptors, and only the thread that called it.

```python
lock = threading.Lock()              # another thread holds it at the moment of the fork
if os.fork() == 0:
    lock.acquire()                   # waits for ever: its owner does not exist in this process

def fresh_lock():
    global lock
    lock = threading.Lock()

os.register_at_fork(after_in_child=fresh_lock)
```

* **Do not fork a process that has threads.** Name the start method:
  `multiprocessing.get_context("spawn")` or `"forkserver"`. On Linux the default was `fork` until 3.13 and
  is `forkserver` since 3.14, so the same program behaves differently on the two.
* **Those two start a new interpreter.** The function and its arguments must be picklable, so no `lambda`, and
  the start belongs under `if __name__ == "__main__":`.
* **Open connections and start threads after the fork**, in the worker's own start hook. Two processes on
  one socket each get a part of the replies.
* **Do not open them at import.** Tornado built an SSL context at import, and on macOS that started threads.
* **A library that keeps a pool, a lock or an idle thread resets it** with `os.register_at_fork`, or
  compares `os.getpid()` before each use.
* **Throw away in the child what describes the parent's connection**: a cache, a counter, a pending reply.
* **Refuse such a fork with an audit hook**: `sys.addaudithook`, and raise on the event `os.fork` when
  `threading.active_count() > 1`. It stops the fork before it happens, also inside `multiprocessing`.
* **Do not count on `-W error`.** Since 3.12 such a fork gives a `DeprecationWarning`. Turned into an error,
  it was raised on 3.15 only. On 3.12 and 3.14 it was dropped, and the fork went ahead in silence.

Failure-mode check: **at the moment of the fork, which locks can another thread hold, and which sockets are
open?**

A lock that a thread waits for is `[R:the-gil-is-not-a-lock]`. An extension module with threads of its own is
`[R:a-rust-thread-pool-does-not-survive-a-fork]`.

## Do not keep an exception after you have handled it: it holds every local on its traceback [R:a-kept-exception-keeps-its-frames]

> Partly held by lint:typed:exception-kept + lint:typed:shared-exception-raised + pack-test:frames_left_in_cycles where the controls pack is installed; an exception passed to a function that keeps it is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits redis-py 547efc3, 0fb05c7; aiohttp dfbf782b, 9d4e1161, af56a675; celery 4c7443d1; starlette 1a01a02 -- read 2026-12-23; extended from commits anyio f94ec6b, 163f10c, 7e13c49; pytest 4637f7cc2; cpython 13bea17666; trio 257e5ba7; psycopg b5361932, read 2026-12-23.

An exception holds its traceback, the traceback holds the frames, and a frame holds its local variables. If
one of those variables is the exception, that is a cycle, and only the cyclic collector can free it.

```python
error = None
for node in nodes:
    try:
        reply = node.ask()
        error = None           # answered: let the earlier error go
        break
    except ConnectionError as e:
        error = e              # `as e` is deleted at the end of the block; this name is not
if error is not None:
    try:
        raise error
    finally:
        del error              # the frame no longer refers to its own exception
```

* **Keep text, not the exception**, if you only want to report it: `traceback.format_exception(e)`,
  or `traceback.TracebackException.from_exception(e)`, which keeps no frame.
* **Clear the name on every way out**, also on the path where a later attempt succeeded.
* **Never raise one shared instance**, such as a constant `NOT_FOUND = HTTPException(404)`. Its traceback
  gets longer with each request: after 100 raises it had 200 entries and kept all 100 frames. Raise a new
  one each time.
* **A queue, a future or a connection that stores an error clears it on close.**
* **Drop it with `e.__traceback__ = None`** when the object must live on. Do the same for `e.__cause__` and
  `e.__context__`: each has a traceback of its own, and it still holds its frames.
* **Do not answer with `gc.collect()`.** The frames also hold sockets and request bodies until then.
* **Test it**: `gc.disable()`, cause the error, and check with a `weakref` that a local of that frame is
  gone.

Failure-mode check: **after this error is handled, which name still points at it?**

Which exceptions to catch is `[R:catch-only-what-you-can-handle]`.

## A closed set of states is an Enum or a Literal, and every branch over it ends in assert_never [R:a-match-ends-in-assert-never]

> Partly held by compiler:mypy:exhaustive-match + lint:typed:forgotten-case + lint:typed:string-state where the controls pack is installed; a lookup in a table with a default, and one comparison that stands alone is held by this instruction alone, and without the pack so is the whole rule.

Name the states as a type, then make the type checker prove that every branch over it
handles all of them.

```python
class Activation(Enum):
    START = auto()
    ENABLE = auto()
    DEPLOY_ONLY = auto()

def apply(a: Activation) -> None:
    match a:
        case Activation.START: ...
        case Activation.ENABLE: ...
        case Activation.DEPLOY_ONLY: ...
        case _:
            assert_never(a)
```

`typing.assert_never` (3.11; `typing_extensions` before) takes an argument of type `Never`.
When every member is handled, the checker has narrowed `a` to `Never` and the call
type-checks. Add a member to `Activation` and every `match` that does not handle it becomes a
**type error at the gate**, naming the function — the guarantee Rust's exhaustive `match` and
Java's sealed switch give (`[R:seal-the-alternatives]`). At runtime it raises, so a value that
slips past the checker fails loudly instead of taking an arbitrary branch; it is a function
call, not an `assert` statement, so `-O` does not remove it. Pyright can also report a
non-exhaustive `match` directly, with `reportMatchNotExhaustive`, and mypy with
`enable_error_code = ["exhaustive-match"]`. Neither is on under `mypy --strict` or in pyright's default.

* **`Enum` for states the program owns; `Literal["a", "b"]` for a closed set of strings at a
  boundary** — a JSON field, a CLI choice — which narrows the same way and costs nothing at
  runtime.
* **Never a bare `bool` for a named state** (`[R:make-illegal-states-unrepresentable]`):
  `push(force=True)` is a guess at the call site, `push(force=Force.YES)` is not, and a third
  option later is an addition rather than a redesign.
* **States carrying different data are a union of dataclasses** — `Pending | Running |
  Failed` — matched with class patterns and closed by the same `assert_never`. That is the
  Python spelling of an enum with payloads, and it is how "a stopped service has no age"
  stays unrepresentable instead of becoming an age of zero (`[R:no-sentinel-values]`).

The guarantee exists only while the checker runs in the gate
(`[R:a-type-hint-is-checked-or-it-is-a-comment]`); without it, `assert_never` is an error
discovered in production.

Failure-mode check: **if a member is added tomorrow, which functions fail to type-check — and
are they all of the ones that branch on it?**

## A function that wants several strings refuses a single string [R:a-string-is-a-list-of-letters]

> Partly held by type:lib.shapes.SequenceNotStr + lint:typed:bare-string-fits + lint:typed:string-passed-as-list where the controls pack is installed; a string given to a parameter of a wider type, such as Iterable[object] is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits airflow b528a94154, 154e3c8cdf, 906ce986e9, 24d41b8909; django 84d7c93feb, f19284b85a; redis-py 0f3a2eb -- read 2026-12-23.

A `str` is a `Sequence[str]`. Its items are its letters. The type checker agrees, so nobody complains.

```python
def load(fields: Sequence[str]) -> set[str]:
    return set(fields)

load("chat_id")       # {'c', 'h', 'a', 't', '_', 'i', 'd'}, and mypy --strict is satisfied
load(("chat_id"))     # the same: without the comma it is not a tuple

def load(fields: list[str] | tuple[str, ...]) -> set[str]: ...    # now both calls are type errors
```

* **Write the parameter as `list[str] | tuple[str, ...]`**, or `Collection[Field]` with a type of your own
  for the item. `Sequence[str]` and `Iterable[str]` both accept a bare string.
  This also refuses a set, dictionary keys and a generator, so add what your callers really pass.
* **At a boundary, refuse it by name**: `if isinstance(fields, str): raise TypeError(...)`. Settings, URL
  parameters and class attributes are not type-checked.
* **Refuse, or wrap it as `[fields]`, but do it once, where the value comes in.** Airflow wrapped one of two
  such settings, and the other one was read letter by letter.
* **Never write `list(value)` on something that may be one string.** `list("ConnectionError")` is fifteen
  letters. redis-py put them in an `except`.
* **Most dangerous in an allow-list**, a list of extensions or a list of recipients.

Failure-mode check: **what does this function do if somebody forgets the brackets?**

The checker that holds the first point is `[R:a-type-hint-is-checked-or-it-is-a-comment]`.

## A type annotation is enforced by a strict checker in the gate, or it is a comment [R:a-type-hint-is-checked-or-it-is-a-comment]

> Partly held by compiler:mypy:no-untyped-def + compiler:mypy:return-value + lint:typed:any-trusted where the controls pack is installed; whether the gate runs the type checker over every file is held by this instruction alone, and without the pack so is the whole rule.

Python evaluates annotations and then ignores them. `def f(x: int) -> str` accepts anything
and returns anything. An annotation becomes a check only when a type checker reads it, and a
checker that does not run in the gate is a reader nobody consults
(`[R:guarantee-needs-a-reader]`).

So the discipline the Rust and Java sets get from their compilers is installed here:

* **A checker runs in the gate, in strict mode** — `mypy --strict`, or pyright with
  `typeCheckingMode = "strict"` — over the whole package, failing the build. Not only in an
  editor, where it is advice; in the gate that blocks the merge.
* **Unannotated means unchecked, and `Any` is contagious.** mypy does not check the body of
  an unannotated function by default, and an `Any` — from an untyped dependency, from
  `json.loads`, from a `# type: ignore` — switches checking off for everything that flows
  from it. Strict mode reports the unannotated functions; `warn_unused_ignores` keeps the
  ignores honest; narrowing at the boundary removes the `Any`.
* **External data is `Any` until parsed.** `json.loads`, `os.environ`, a request body, a CSV
  row: none of these is the type it is annotated as. Parse it at the boundary into a typed
  object and let the interior trust the type (`[R:parse-dont-validate]`,
  `[R:a-value-type-is-frozen-and-validated]`). `typing.cast()` is an assertion the checker
  accepts on your word; it is not a parse.

Under a gating checker, annotations are the closest this language comes to type-driven
design, and the constructs are worth using deliberately: `NewType` for domain identifiers —
it adds no wrapper object at runtime, the value is the underlying `str`, and the checker
still keeps two `NewType`s over `str` apart (`[R:newtype-liberally]`, without the cost
caveat `[R:a-wrapper-type-is-not-free-here]` needs in Java); `Literal` and `Enum` for closed
sets (`[R:a-match-ends-in-assert-never]`); `Final` for constants; `Protocol` for interfaces.

Failure-mode check, for every annotation relied on: **what fails the build if this
annotation is false?** If nothing does, it is documentation, and documentation drifts
(`[R:doc-currency]`).

## A value type is a frozen dataclass that validates in its constructor, with raise, never assert [R:a-value-type-is-frozen-and-validated]

> Partly held by lint:typed:dataclass-not-frozen + lint:typed:mutable-field-in-frozen + lint:ruff:S101 where the controls pack is installed; a dict or tuple used as a record, and a constructor that checks nothing is held by this instruction alone, and without the pack so is the whole rule.

Python cannot make fields private or construction exclusive, so
`[R:make-illegal-states-unrepresentable]` and `[R:parse-dont-validate]` are approximated with
the constructs that come closest — and the approximation is the default shape of a value,
not a careful exception.

```python
@dataclass(frozen=True, slots=True)
class Port:
    value: int

    def __post_init__(self) -> None:
        if not 1 <= self.value <= 65535:
            raise ValueError(f"port out of range: {self.value}")
```

* **Frozen.** `frozen=True` makes assignment after construction raise, so the check in
  `__post_init__` stays true for the object's life; a mutable dataclass validated at
  construction is valid until the first assignment. `slots=True` (3.10+) refuses attributes
  the class does not declare, so a misspelt field is an error rather than a new attribute.
* **Validate in the constructor, and raise.** `__post_init__`, or a classmethod named for the
  source (`Port.parse(s: str)`) when parsing is involved. **Never `assert`**: assertions are
  compiled out under `-O` and `PYTHONOPTIMIZE`, so validation written as `assert` holds in
  development and disappears in the deployment that matters. An `assert` states what the
  code believes is already true; it is not a check on input. ruff's `S101` finds them.
* **Frozen is one level deep.** A `list` field in a frozen class can still be changed, and it makes the
  instance unhashable. Use `tuple` and `frozenset` for the fields.
* **Equality and hashing are one decision.** Defining `__eq__` in a class silently sets
  `__hash__` to `None`, and a non-frozen `@dataclass` does the same, so instances become
  unhashable. Frozen with `eq=True` generates a consistent `__hash__`. Do not reach for
  `unsafe_hash=True` on a mutable class: an object whose hash changes while it sits in a set
  is lost inside it, the failure `[R:equality-is-one-contract]` describes for Java. A type
  used as a key is frozen, or it is not used as a key.
* **A dict is not a record.** `{"host": ..., "port": ...}` has no type, accepts any key,
  misspells silently and validates nothing. Internally, a dataclass; at an external JSON
  boundary, a parse into one, or a pydantic model, which is the same discipline with a
  library carrying it. `TypedDict` types dicts you do not control; it does not model values
  you do.

`frozen` is enforced by `__setattr__`, and `object.__setattr__` defeats it. That is the
escape hatch for normalising a field inside `__post_init__`, and nowhere else.

Failure-mode check, for every domain value: **where is the one place an invalid instance is
refused, and does that place survive `python -O`?**

## A resource is acquired in a with statement, never left for the garbage collector to close [R:a-with-block-owns-the-resource]

> Partly held by lint:typed:resource-without-with + lint:typed:acquired-outside-with + lint:typed:resource-across-yield where the controls pack is installed; a class of your own that has close() and no __exit__ is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits psycopg b5361932 -- read 2026-12-23, for what was added that day.

Acquire every resource in a `with` header. The context manager's `__exit__` runs on every
exit — return, exception, `break` — and that is the only release Python promises promptly.

```python
with open(path, encoding="utf-8") as f, lock:
    data = f.read()
```

The habit to refuse is leaning on CPython's reference counting. `open(path).read()` usually
closes the file at once on CPython, because the refcount drops to zero. "Usually" excludes a
traceback that keeps the frame alive, a reference cycle, every other implementation, and the
`ResourceWarning: unclosed file` that a test run with warnings as errors turns into a
failure. It is a behaviour of an implementation, not a guarantee of the language.

Three cases where a plain `with` is not enough and the discipline still applies:

* **A resource whose lifetime is an object's**, not a block — a client, a pool. The owning
  class implements `__enter__`/`__exit__`, or is built with `contextlib.contextmanager`, and
  the discipline moves up a level: the caller holds *it* in a `with`. `__del__` is not a
  substitute; it runs late or never, and an exception inside it is printed and discarded.
* **A variable number of resources** — open N files. `contextlib.ExitStack` registers each as
  it is acquired and releases all of them, in reverse, if a later acquisition fails.
* **A generator that holds a resource across `yield`.** Its `finally` runs only when the
  generator is exhausted, closed or collected, so a consumer that stops early leaves the
  resource open until then. Close the generator explicitly (`contextlib.closing`), or
  move the resource's `with` out so it encloses the whole iteration instead of living inside
  the generator. An async generator is closed even later:
  `[R:close-an-async-generator-with-aclosing]`.

ruff's `SIM115` flags an `open` outside `with`, but not a socket, a `TemporaryDirectory` or
`lock.acquire()`. `ResourceWarning` finds the first two in a test run, if pytest has
`filterwarnings = ["error"]`.
`-W error::ResourceWarning` alone prints the warning and passes.

Failure-mode check, for every resource: **if the next line raises, which construct releases
this?** If the answer is the garbage collector, nothing does on a schedule anyone controls.

## An exception with its own constructor passes the same arguments to super().__init__ [R:an-exception-survives-pickling]

> Partly held by lint:typed:exception-not-rebuilt + pack-test:lost_by_pickling where the controls pack is installed; an argument that cannot be pickled, or that changes before super().__init__ is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tornado 4fd1d483; airflow ab45296093; requests 3ff3ff21; sqlalchemy 2f4abe24d; urllib3 74bdf08, 97edbfa; paramiko 30f6f98, e1d09fe; aiohttp dd9db9a0; pydantic 03c7e0fb -- read 2026-12-23.

`pickle` rebuilds an exception by calling the class with `self.args`, and `args` is what
`super().__init__` was given.

```python
class QuotaExceeded(Exception):
    def __init__(self, user, limit):
        super().__init__(f"{user} is over {limit}")   # args has one item, __init__ wants two
        self.user, self.limit = user, limit

class QuotaExceeded(Exception):
    def __init__(self, user, limit):
        super().__init__(user, limit)                 # the same arguments, in the same order
        self.user, self.limit = user, limit

    def __str__(self):
        return f"{self.user} is over {self.limit}"
```

Raised in a worker, the first one gives the parent `BrokenProcessPool`, and every later job on that pool
fails too. With `multiprocessing.Pool` the parent waits for ever. The real error is only on stderr.

* **Pass every constructor argument on, and build the text in `__str__`.**
* **An argument must be picklable itself.** With a lock or a socket among them `dumps` fails. Pass its name.
* **Take them by position.** A keyword-only parameter (`*, port`) cannot be filled from `args`.
* **With one parameter the mistake is silent**: the message is put into the message, `port out of range:
  port out of range: 7`.
* **If the signature must stay, write `__reduce__`**, and do it on the base class, for subclasses too.
* **This holds without a pool in sight.** A cache or a debugging tool pickles exceptions too, and
  `copy.copy(e)` fails with the same `TypeError`.
* **Turn on `B042` of flake8-bugbear.** ruff 0.17 does not have it.
* **Test it**: for each exception class, compare `pickle.loads(pickle.dumps(e))` with `e`: type, `str` and
  `vars`.

Failure-mode check: **does `type(e)(*e.args)` build the same exception?**

What an exception must carry is `[R:catch-only-what-you-can-handle]`.

## An iterator yields its items once, and a second pass silently sees nothing [R:an-iterator-is-consumed-once]

> Partly held by lint:typed:iterator-read-twice + lint:ruff:B031 where the controls pack is installed; an iterator kept in an attribute and read by two methods is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits sqlalchemy a1a59d3a0 -- read 2026-12-23, for what was added that day.

An *iterable* can be iterated many times; an *iterator* once. A `list` is an iterable. A
generator, `map`, `filter`, `zip`, `enumerate`, `reversed`, a `csv.reader` and an open file
are iterators: each item is produced once and gone, and a second loop over an exhausted
iterator is **an empty loop, not an error**.

```python
rows = (parse(line) for line in f)
if not all(r.valid for r in rows):     # consumes rows, all of them if all are valid
    raise BadInput
total = sum(r.amount for r in rows)    # sums what is left: 0
```

`all()` over an empty iterator is `True`, `sum()` is `0`, and a `for` loop runs zero times.
Every one of those is a confident answer.

* **The signature states the number of passes.** `Iterable[T]` is a promise to iterate
  once. A body that iterates twice asks for `Sequence[T]` (or `Collection[T]`), and then a
  caller passing a generator is a type error at the gate instead of a silent empty pass
  (`[R:a-type-hint-is-checked-or-it-is-a-comment]`). Inside, `items = list(items)` is the
  honest conversion when the function must accept any iterable.
* **Never peek by consuming.** `next(it)` to test for emptiness removes the first item.
  Materialise, or use `itertools.tee` — which buffers everything one branch is ahead of the
  other, so it is no cheaper than a list when one branch runs to the end first.
* **A generator is the right shape for one streaming pass** over data too large to hold.
  That is the reason to keep it, and the reason to keep its consumer to one loop.

Failure-mode check, for every iterable a function receives or builds: **how many times is
this iterated, and what does the second pass see?**

## Return NotImplemented for a type the operator does not know [R:an-operator-returns-notimplemented]

> Written down from Commits pydantic 31edf22f, a187a654; scrapy 983e6c11; django a2f8a4a6f9; rpds f378d24 -- read 2026-12-23.

`NotImplemented` means "ask the other one". Python then tries the reflected method, and only after that
gives up: `==` becomes `False` and `<` raises `TypeError`.

```python
def __eq__(self, other):
    if not isinstance(other, Money):
        return NotImplemented            # not False, and not raise NotImplementedError
    return self.value == other.value
```

With `return False` there, `Money(1) == ANY` was `False` and `ANY == Money(1)` was `True`, with `ANY` from
`unittest.mock`. In `__lt__` and `__gt__` it made `Money(1) < 3` and `Money(1) > 3` both `False`, where a
`TypeError` should have named the mistake.

* **Do it in every operator with two operands**: comparison, arithmetic, `|`, and `__iadd__`.
* **Do not raise `NotImplementedError`.** `Raises() in [1]` then failed, though `in` only asks a question.
* **Return it, do not test it.** `bool(NotImplemented)` is a `TypeError` in 3.14 and was true with a warning
  in 3.12. So `not self.__eq__(other)` is wrong. Write `not self == other`, or leave `__ne__` out.
* **With `__eq__`, define `__hash__` too** or the object cannot be hashed. A frozen dataclass writes both
  (`[R:a-value-type-is-frozen-and-validated]`).
* **Test both orders**: `a == b` and `b == a`, with a foreign type and with `ANY`.

Failure-mode check: **what does this operator return for a type that did not exist when it was written?**

## Catch the exception you can handle, keep its cause, and never swallow the rest [R:catch-only-what-you-can-handle]

> Partly held by lint:ruff:BLE001 + lint:ruff:S110 + lint:typed:own-bug-caught where the controls pack is installed; a named exception that the handler turns into a wrong answer is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits anyio 003e5d6; celery 9258b0bb; psycopg bf06859d, 534e0cba; cpython 59cba59b15 -- read 2026-12-23, for what was added that day.

A handler is a claim: **I know what this failure means and what to do instead.**

* **Catch exactly the exceptions for which that claim is true**, around the smallest block that can
  raise them.
* **Never write a bare `except:` or `except BaseException:`** outside the outermost frame of a
  program. They catch `KeyboardInterrupt`, `SystemExit` and, since 3.8, `asyncio.CancelledError`. A
  handler meant for a network error then makes the process ignore Ctrl-C and turns a cancelled task into
  one that keeps running. If cleanup is the point, `finally` or a `with` block does it without catching
  anything.
* **Keep `except Exception` for a boundary**: a request handler, a worker loop, a plugin call. The
  policy there is "record it and keep serving", and it records the traceback (`logger.exception`), not
  only a message. Inside library code it reports every bug in the `try` block as the failure it was
  meant for: an `AttributeError` from a typo becomes "service unavailable".
* **Give a reason beside `except ...: pass`.** It is a decision to lose information. Usually the
  honest form is `contextlib.suppress(FileNotFoundError)`: narrow, and named.
* **Translate with `raise New(...) from err`.** The traceback then reads "The above exception was the
  direct cause". Without `from`, Python still chains, but labels it "During handling of the above
  exception, another exception occurred", which reads as a second bug. Use `from None` only to hide the
  cause on purpose, at a public boundary.
* **Raise a type that names the failure**, not a bare `Exception` or `ValueError` whose message is the
  only description. A package defines one base exception and a subclass per condition a caller can act
  on, with the values as attributes, so a handler matches on type and reads fields instead of parsing a
  message. Pass the values to `super().__init__` by position, `PortOutOfRange(70000)`: a keyword-only
  parameter breaks a process pool (`[R:an-exception-survives-pickling]`).
* **Look up first, call afterwards.** `try: obj.send(x)` with `except AttributeError` also catches an
  `AttributeError` from inside `send`. Get the method inside the `try` and call it after. anyio and Celery
  each hid a real bug this way.
* **Turn on ruff's `E722`, `BLE001`, `S110` and `B904`.** They catch a bare `except`, a blind `except
  Exception`, `try`-`except`-`pass`, and a raise without `from` inside `except`.

Failure-mode check, for every handler: **what does this `except` actually catch, bugs inside its `try`
block included, and what does the program do instead for each?**

Naming the failure is `[R:exceptions-name-what-failed]` in Java and `[R:errors-name-what-failed]` in Rust.

## Leaving an async for early does not close the generator: hold it in aclosing [R:close-an-async-generator-with-aclosing]

> Partly held by lint:typed:async-generator-left-open + lint:typed:async-generator-hidden + pack-test:lib.runtime_guards where the controls pack is installed; a generator that a library returns under the type AsyncIterator is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits django 9e06baf2e4; starlette ff5b4df; redis-py 4058635; psycopg b5361932 -- read 2026-12-23.

`async for` never calls `aclose()`. When you leave the loop early, the event loop closes the generator
later, in a task of its own.

```python
async def rows(conn):
    try:
        for row in ("a", "b"):
            yield row
    finally:
        await release(conn)

async for row in rows(conn):                  # `return` here: the caller goes on,
    return row                                # and release() has not run yet

async with aclosing(rows(conn)) as it:        # contextlib, Python 3.10
    async for row in it:
        return row                            # release() has finished before the caller goes on
```

* **Put `aclosing` around every async generator you do not read to the end.** An exception in the loop body
  is also an early exit.
* **Do the same at each level.** Closing an outer generator does not close the one it reads with a plain
  `async for`. That one is again closed later.
* **Give the generator to the caller as a context manager** (`@asynccontextmanager`) where it owns a
  connection. Then nobody can forget.
* **Do not `yield` inside `asyncio.timeout()` or a `TaskGroup` in a generator.** The timeout cancels the
  consumer's own `await`, which ends in `CancelledError`, not `TimeoutError`. A `TaskGroup` ends with an
  error even under `aclosing`. ruff reports both as `ASYNC119`, which needs `preview = true`.
* **If the source may be any async iterable, test for `aclose` first**, as Django's `maybe_aclosing` does.
* **Annotate the return as `AsyncGenerator`**, not `AsyncIterator`: only the first has `aclose`, so a type
  checker accepts it in `aclosing`.
* **A plain generator with a `finally` needs `contextlib.closing`** if an exception can leave the loop. The
  traceback keeps the generator alive.
* **Test it**: leave the loop after the first item, and assert on the next line that the resource is back.

Failure-mode check: **if this loop ends after its first item, which line closes the generator?**

The general form is `[R:a-with-block-owns-the-resource]`. Why the traceback holds it is
`[R:a-kept-exception-keeps-its-frames]`.

## Every task and thread has an owner that holds a reference and awaits its outcome [R:every-task-has-an-owner]

> Partly held by lint:typed:task-without-owner + lint:typed:result-may-be-unread + lint:ruff:TID251[asyncio.create_task] where the controls pack is installed; a task or a future that a library starts is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tornado bffed1aa; redis-py 56b254e; uvicorn 83303ff -- read 2026-12-23, for what was added that day.

A task nobody holds is a task nobody can cancel, wait for, or hear fail. The event loop keeps
only weak references to tasks, so a task whose result is not saved can disappear
mid-execution; and an exception in a task is delivered only to whoever awaits it.

```python
asyncio.create_task(send_metrics())       # may be collected; its error is lost

async with asyncio.TaskGroup() as tg:     # 3.11+
    tg.create_task(send_metrics())
    tg.create_task(refresh_cache())
# both have finished here; if one failed, the other was cancelled and the error raised
```

* **Structured concurrency is the default**: `asyncio.TaskGroup`, or a nursery in `anyio` or
  `trio`. Child tasks cannot outlive the block, a failure in one cancels its siblings, and the
  errors arrive as an `ExceptionGroup` the caller handles with `except*`. The owner of every
  task is the block, visibly.
* **A genuinely long-lived background task belongs to an object with a lifecycle** — a
  service with `start()` and `stop()` — that keeps its tasks in a set, discards each on
  completion with `add_done_callback`, reads each one's exception there, and cancels and
  awaits the rest on shutdown.
* **`asyncio.gather` is not an owner.** Without `return_exceptions=True` it propagates the
  first failure and leaves the other awaitables running with nobody waiting for them; with
  it, failures arrive as values that must be checked as values. `TaskGroup` has neither
  problem.
* **Threads get the same owner**: a `ThreadPoolExecutor` in a `with` block whose futures are
  collected, rather than `Thread(...).start()` and a hope. A future's exception is raised only
  by `result()`; a future nobody collects fails silently.

ruff's `RUF006` flags a `create_task` whose result is discarded, and one bound to a name that is never
used. It does not see `loop.create_task`, a thread or an executor future. mypy's
`unused-awaitable` finds the dropped task by its type, so also through a helper that returns one.

Failure-mode check, for every task or thread started: **who awaits this, who cancels it on
shutdown, and where does its exception go?**

## Every text read and write names its encoding [R:open-names-its-encoding]

> Partly held by lint:typed:text-without-encoding + lint:ruff:PLW1514 where the controls pack is installed; a text file that a library opens for you is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits black eedfc38; flask 33145c36; pip dc9efc856 -- read 2026-12-23, for what was added that day.

Text I/O without an `encoding` argument uses the locale's preferred encoding. On Linux and
macOS that is almost always UTF-8, which is why the omission passes every test on a Mac and
on a Linux CI runner. On Windows it is usually a legacy code page — cp1252 in Western locales
— so the same code reads a UTF-8 file containing `é` or `—` as two or three wrong characters,
or raises `UnicodeDecodeError` on a byte the code page does not map.

The silent case is the expensive one: cp1252 maps almost every byte, so a UTF-8 file often
decodes **without error** into mojibake, which the program processes and writes back,
corrupting the file it was only asked to read.

* **Name it every time**: `open(p, encoding="utf-8")`, `p.read_text(encoding="utf-8")`,
  `subprocess.run(..., text=True, encoding="utf-8")` when the child is known to write UTF-8.
  When the locale is genuinely wanted — output for a user's console — say so with
  `encoding="locale"` (3.10+), which states the decision instead of inheriting it.
* **Bytes stay bytes until a decision is made.** Read in binary when the encoding is unknown
  or the data is not text, and decode at the boundary with an explicit codec and an explicit
  `errors=` policy. `errors="ignore"` deletes data; prefer `"strict"` and handle the failure,
  or `"replace"` where the loss is acceptable and visible.
* **CSV is text with its own line handling**: `open(p, newline="", encoding="utf-8")`. A UTF-8
  file saved by a spreadsheet often starts with a byte-order mark; `encoding="utf-8-sig"`
  reads it with or without one.

PEP 597 (3.10) added `EncodingWarning`, enabled with `-X warn_default_encoding`, which reports
every call that relies on the default, `subprocess` with `text=True` included; turn it on in the test
run. ruff's `PLW1514` flags `open`, `Path.read_text`, `TextIOWrapper` and `NamedTemporaryFile` without
`encoding`. It is a preview rule: without `preview = true` ruff prints a warning, checks nothing and
exits 0. It does not look at `subprocess`.

Python 3.15 made UTF-8 the default (PEP 686). On the same Windows machine, the same line read `é` as two
wrong characters on 3.14 and as `é` on 3.15. An argument whose meaning changes with the interpreter
version is one to write down.

This is `[R:xplat-fixtures]` at the level of an API call: the bug lives exactly where the
platforms differ, and a suite that runs on one platform cannot see it.

Failure-mode check, for every text read or write: **what does this line do on a Windows
machine with a cp1252 locale, given a file containing one non-ASCII character?**

## A subprocess is run from an argument list, and its exit status is checked [R:subprocess-run-checks-its-exit]

> Partly held by lint:ruff:TID251[subprocess] + lint:typed:raw-child + type:lib.child.run where the controls pack is installed; a child process that a library starts is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits poetry e92de61e -- read 2026-12-23, for what was added that day.

`subprocess.run` reports a failure by **returning**. Without `check=True` a non-zero exit
status is a field on the result that nobody reads, and the program carries on with empty
output as if the command had succeeded — the verdict lost in transit that
`[R:verdict-survives-the-channel]` describes, built into the standard library's default.

```python
subprocess.run(["git", "push"])                 # a failed push is ignored
subprocess.run(["git", "push"], check=True)     # raises CalledProcessError
out = subprocess.run(cmd, check=True, capture_output=True,
                     text=True, encoding="utf-8").stdout
```

* **`check=True` on every call**, or an explicit `returncode` test on the very next line when a
  non-zero status is an expected answer — `grep` exits 1 for "no match". The exception carries
  the command, the status and, when captured, the output; handle it where the program knows
  what the failure means (`[R:catch-only-what-you-can-handle]`).
* **Pass a list, not a string, and no `shell=True`.** With a list, each element is one
  argument and nothing is interpreted. A string with `shell=True` hands the line to a shell,
  so a path containing a space becomes two arguments and one containing `;` or `$(...)`
  executes. When a pipeline is genuinely needed, connect the processes in Python, or quote
  with `shlex.quote` — knowing that it quotes for POSIX shells and not for `cmd.exe`.
* **Set a `timeout`** on anything that can hang — a network command, a tool waiting for input
  that will never come — and pass `stdin=subprocess.DEVNULL` to a child that should not read.
  The timeout kills one process: what a shell had started runs on
  (`[R:a-stopped-command-takes-its-children]`).
* **Name the interpreter deliberately.** Run Python with `sys.executable`, never `"python"`,
  which is whichever interpreter `PATH` finds first; for any other tool, `shutil.which` makes
  the resolution explicit and testable.

ruff's `PLW1510` (`subprocess.run` without `check`) and `S602`, `S604`, `S605` (a shell, `os.system`
included) hold the mechanical half. `PLW1510` looks at `run` only: a `subprocess.call` or a `Popen.wait()`
whose status nobody reads passes. Use `run` or `check_call`. `S603` reports every call whose arguments
are not literals, so it marks a place to read, not a mistake.

Failure-mode check, for every external command: **if this exits non-zero, which line notices —
and what does a filename with a space do to it?**

## The GIL serialises bytecode, not your invariants: shared state still needs a lock [R:the-gil-is-not-a-lock]

> Partly held by type:lib.guarded.Guarded + lint:typed:written-without-its-lock + pack-test:lost_updates where the controls pack is installed; shared state in a class with no lock at all, a check then an act on a dict, and threads used for CPU work is held by this instruction alone, and without the pack so is the whole rule.

The GIL guarantees that one thread executes Python bytecode at a time. It does not guarantee
that **your** operation runs without another thread's in the middle of it. Since 3.10, CPython
switches threads at calls and at the jump back of a loop, so any call between the read and the
write is a place to lose an update.

```python
total = total + price(item)   # read, call, write: another thread can run during the call
if key not in cache:          # check
    cache[key] = build(key)   # act: two threads both build, and one result is lost
```

* **Every read-modify-write or check-then-act on shared state happens under a
  `threading.Lock`**, held in a `with` block that covers the whole invariant — both fields,
  the check and the act. That single operations on built-in containers happen to be atomic in
  CPython (`list.append`, `d[k] = v`) is an implementation detail, not a contract, and it
  covers one operation, never a sequence of them.
* **Prefer not sharing.** A `queue.Queue` between threads, or work handed to an executor that
  returns results, leaves no shared mutable state to protect; one owner per piece of state
  needs no lock at all.
* **Threads do not parallelise CPU-bound Python.** They overlap I/O, because blocking I/O
  releases the GIL. For CPU-bound work use processes (`ProcessPoolExecutor`), or move the loop
  into code that releases the GIL, such as NumPy or a native extension. Measure before
  claiming a speed-up: a threaded CPU-bound version can be slower than the serial one, from
  contention on the GIL itself.
* **A passing test proves nothing on a build with the GIL.** Eight threads that each ran
  `counter += 1` 300,000 times lost nothing on 3.12, 3.14 and 3.15, and a million updates on 3.14t.
  With a call in the middle, the first three lost between 77,000 and 308,000.
  Run the threaded tests on a free-threaded build.

The free-threaded build (PEP 703, `python3.13t` onwards) has no GIL. Code that was correct
only because of it — the unlocked counter that never lost an update — becomes
visibly wrong there. Write as if the GIL did not exist, and the question has one answer on
both builds.

Failure-mode check, for every piece of state two threads can reach: **which lock covers the
whole invariant, and what happens if the switch comes between these two lines?**

## Test for None with `is None`, never by truthiness, and use `is` for nothing but singletons [R:truthiness-is-not-presence]

> Partly held by lint:typed:truth-of-optional + lint:typed:truth-of-unknown + lint:typed:is-on-value where the controls pack is installed; a type without None, where zero or the empty value was made to mean absent is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits celery 1ea3d4f6; poetry 1c61afe3, e6f1ded9; redis-py 5294559; airflow 37ab48778c; pandas 52f50f0578 -- read 2026-12-23, for what was added that day.

Truthiness answers **is this empty or zero?**, and Python lets it stand in for **is this
present?** Those are the same question only when no empty or zero value is legitimate —
and the code that relies on it rarely checks.

```python
def ship(qty: int | None = None) -> None:
    qty = qty or DEFAULT_QTY      # ship(qty=0) ships the default quantity
```

* **Presence is tested with `is None` / `is not None`**, always, where the type is
  `T | None`. The type checker narrows on it and no reader can misread it.
* **Emptiness is tested by truthiness only where the type cannot be `None`** and emptiness
  is genuinely the question — `if not items:` on a `list[Item]`. There it is the idiom, and
  correct.
* **`x or default` is a falsiness fallback, not a `None` fallback.** Write
  `default if x is None else x`.

Settings suffer most, because zero and `False` are what a careful user writes. Celery polled for ever on
`timeout=0`, Poetry ignored `verify=False`, Airflow ignored `retries=0`, and redis-py dropped a search
radius of zero. No linter finds this. A property test does: for every value of the type, what the caller gave
is what is used.

`is` compares identity. Use it for singletons — `None`, `Ellipsis`, `NotImplemented` — and
for enum members, and for nothing else. `x is 256` is true on CPython and `x is 257` was
false up to 3.14 and true on 3.15, because small integers are cached and the
cache grew; string identity depends on interning. The answer
changes with the value and the implementation, which is the worst kind of correct in
testing — `[R:identity-is-not-equality-for-boxes]` is the same hazard in Java. ruff's
`F632` flags `is` against a literal, and the interpreter itself warns since 3.8.

This is `[R:no-sentinel-values]` at the level of the language: `None` is the one value whose
meaning is *absent*, and `is None` is the one test that means only that.

Failure-mode check, for every condition on a value that may be absent: **can this value be
0, empty or False legitimately — and if it is, which branch runs?**

## Inside a clause's braces the language is AnTT: naturals stop at 0, division by 0 is 0, and a Bool is not a claim [R:a-clause-is-antt-not-rust]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (How clauses see values), rattle/docs/GUIDE.md (Contracts) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21.

A clause never runs. It is a proposition about mathematical values, in AnTT's syntax:

| Code | In a clause |
|---|---|
| `u8` to `u64`, `usize` | `ℕ`. **`a - b` stops at 0, and `a / 0` is 0.** |
| `i32` and other signed types | `ℤ`, with its own operators: `x <ℤ pos 100`, `x +ℤ pos 1` |
| `f(a, b)`, `xs.len()` | `f a b`, `length xs.now` |
| `a & b`, `x << k` on `u32` | `bit_and a b`, `x * 2 ^ k % 2 ^ 32`. **`^` is a power.** |
| `bool` | `Bool`, a value and not a claim: `result ≡ true ↔ a < 3`, or `result ≡ ltb a 3` |
| `x: &T` | `x.now` |
| `x: &mut T` | `x.old` at the call, `x.new` when the borrow ends |
| `--` | a comment to the end of the line |

* **State subtraction so truncation cannot hide.** `result ≡ a - b` also holds of a result of 0
  when `b > a`. Write `result + b ≡ a`, or carry `b ≤ a` beside it.
* **State a divisor's non-zero condition** instead of relying on the quotient to express it.
* **`.new` of a `&mut` belongs in an `ensures`.** In a `requires` or an invariant it can make the
  contract empty, and the compiler's check for that reads only the text, so it misses forms.
* **A clause sees only** the function's parameters, `result`, the prelude, `specs.NAME`,
  `types.NAME` and what a `ghost { from .. use .. };` brings. It cannot call a Rattle function;
  the vocabulary goes in `specs/`.

The truncating minus is `[R:no-sentinel-values]` in arithmetic: 0 stands both for zero and for
*not representable*.

Failure-mode check, for each `-` and `/` in a clause: **what does it say when the right side is
larger, or zero?**

## A caller knows a callee's `ensures` and a loop knows its invariant, and nothing else [R:a-fact-crosses-a-call-only-if-stated]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop, Invariants, Answering goals) and skills/rattle/references/errors.md -- read 2026-12-21.

Rattle checks each function against the **contracts** of the ones it calls, and each loop body
against its **invariant**. Bodies and history are not visible.

* **A caller sees only the `ensures`.** If a goal needs something a callee plainly does, state it on
  the callee. Name each clause (`ensures sorted { .. }`), so callers cite `.ensures.sorted`.
* **A loop forgets everything its invariant omits.** Include the bounds (`now.low ≤ now.high`), the
  lengths that do not change, and the invariant of any struct the loop writes to.
* **Relate a `&mut` to its entry value**: `now.v.old` is its current value inside the loop,
  `now.args.v.old` its value when the function began.
* **Write every loop's invariant first**, then see which goals the tactic leaves.
* **Prefer `for x in xs` with an invariant over what is left** (`now.x-iterator`) to an index loop.
  It matches a spec that recurs on the list, and is the easiest form to prove.
* **Total code needs a measure** for each `while` and `loop`, and a size for each recursive function.
* **An invariant behind a `Model` reaches callers only if an accessor repeats it** in its `ensures`.
* **Tactics do no induction.** A fact about a recursive spec is a lemma by cases with a recursive
  call, `pub`, added to the default tactic's rule set.

A tactic that stops at its own limit has said nothing about the goal. Cut the goal into smaller
typed steps before concluding that it is false.

Failure-mode check, for an open goal: **which printed fact implies it, and if none does, which
contract or invariant should have said so?**

## A foreign function's contract is assumed, not proved, and one false axiom voids the whole verdict [R:a-foreign-contract-is-an-axiom]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md (With foreign code, With axioms in proofs) and rattle/docs/THREAT_MODEL_DETAILS.md (With foreign code) -- read 2026-12-21.

Every foreign function is a hole in the proof, exactly as wide as its declared contract is wrong.

* **Silence is a claim.** A safe foreign function with no clause is assumed to be safe for all
  arguments, to return valid values of its types and not to exit. One that takes a raw pointer with
  no starred clause is assumed to touch nothing there. So with `memset` declared `safe`, a
  caller that passes a `MaybeUninit`'s `as_mut_ptr()` can prove that it kept its old contents.
* **Take a `&mut` where C writes**, or ask for the bytes with `requires*`. Do not pass a bare
  pointer and leave the rest to a comment.
* **Write only what the C documentation guarantees**, called from any threads at once, including on
  an error return. Leave out what merely happens to hold.
* **Read an axiom as the logic means it.** Everything that lets a contract say less than it reads
  (`[R:a-name-in-a-clause-pattern-binds]`) lets an axiom assume **more**.
* **Check the axiom list like a lock file.** The verdict prints every axiom and writes
  `NAME.verdict.axioms`. Commit the expected list and fail CI on any difference. If the file and
  the printed list disagree, the printed one is right.
* **The same applies to `axioms = [..]`** in a build file, such as excluded middle and choice. Every
  dependent crate must list them, and the verdict holds only if they do.
* **The claim gets weaker as well.** With foreign code, the verdict covers MIR and not the
  executable, so the backend's handling of it, the linker and libc are trusted too.

Keep foreign calls in one small crate, so there is one place to read.

Failure-mode check: **for each line of the axiom list, what would I show a sceptic to justify it?**

## In a clause's pattern a constant, variant or literal can bind a fresh variable: compare with `≡` instead [R:a-name-in-a-clause-pattern-binds]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md (Known holes, Misleading contracts) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21.

In Rust, a constant in a pattern compares. In a Rattle clause, which is AnTT, a name that is not a
constructor in scope **binds**:

| In a clause | What it matches |
|---|---|
| `Some LIMIT ↦ ..` | any `Some`, its content now called `LIMIT` |
| `Some 1u8 ↦ ..`, `Some -1 ↦ ..`, `Some 'a' ↦ ..` | any `Some`: a suffix, a sign or quotes make it a name |
| `Some Color::Red ↦ ..` on an `Option<&Color>` | any `Some`: the value is a reference, not the enum |
| `x∷[]` with no spaces | any list: it is one variable |
| a constructor misspelled or not imported, after the first case | everything left: it is a variable |

* **Compare, don't match, against a known value**: `result ≡ Some types.LIMIT`, or bind on purpose
  and then compare, `Some k ↦ k ≡ types.LIMIT`.
* **Constants come from `types`**, by module path: the crate root's is `types.LIMIT`, a module's is
  `types.window-LIMIT`. `types.LIMIT` written inside `window` is still the root's.
* **Write a constructor by its path**, `types.Green`. A misspelled path is an error in any case; a
  misspelled bare name is refused only in the first.
* **Put spaces around every operator**, in patterns and in expressions. `n+1` is a name.
* **Suspect the arm that proved for free.** Nothing warns, so the test is
  `[R:break-the-body-to-test-the-contract]`: return the wrong constant and expect a refusal.

Failure-mode check, for every name in a clause's pattern: **did I mean to introduce it, or to
compare with it?**

## An open goal is answered or reported, never closed by weakening the contract or switching the prover off [R:a-proof-never-weakens-the-claim]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop) and rattle/docs/THREAT_MODEL_DETAILS.md (The adversary) -- read 2026-12-21.

AnTT stops a proof from cheating. Nothing stops a **contract** from being edited until it is easy, and
the diff then reads as proof work.

* **Never do any of these as a step in a proof.** Each turns a red build green without proving what
  was asked:
  * weakening or deleting an `ensures` clause, or a line of `specs/`;
  * strengthening a `requires`, which moves the obligation to callers, or to nobody when the only
    callers are unproved;
  * `proved = False`, an entry under `unproved`, or an entry under `axioms` in `BUILD.bazel`;
  * removing `#[total]` or `#[never_panics]`, or adding `#[partial]` or `#[unconfined]`.
* **Change a specification only when the person who owns it asks**, and in a commit that says so.
* **When a goal stays open, ask first whether it is true from the printed facts.** If it is not, a
  fact is missing or the code has a bug: strengthen the loop invariant or the callee's `ensures`, or
  fix the code.
* **If it is true, prove a lemma**, usually a short induction, and add it to the default tactic's rule
  set. Twenty runs or more is normal.
* **If it cannot be closed, report the goal by name and why.** An honest open goal is worth more than
  a verdict on a different claim.
* **Review the diff of `src/` signatures, `specs/`, `lemmas/` and `BUILD.bazel` by eye.** The proofs
  need no such review; that is what the checker is for.

Failure-mode check: **compared with the contract before I started, what does this one no longer
promise?**

How a missing fact reaches a caller is `[R:a-fact-crosses-a-call-only-if-stated]`. Reviewing against the
contract is `[R:review-against-contract-not-plan]`.

## Read the skill in the pinned checkout and copy names from the build's output: Rattle is not Rust, and AnTT is not Lean or Agda [R:a-rattle-name-is-copied-not-guessed]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), the root agent instructions, skills/rattle/SKILL.md and skills/antt/SKILL.md -- read 2026-12-21.

Rattle looks like Rust, and its contracts look like Agda. Both resemblances mislead, and no
assistant should be assumed to know either language from training: it was released on
2026-12-17.

* **Read before writing**, from the checkout the project is pinned to, so the text matches the
  compiler: `skills/rattle/SKILL.md` for `.rt` files, contracts and proofs,
  `skills/antt/SKILL.md` for `.antt` files, and `rattle/docs/GUIDE.md` once.
* **Copy goal and fact names from the build's output.** They are made from the code's shape: a
  loop over `while n > i` is `loop-n`, and a repeated name gains `-2`. Renaming a variable
  renames goals. A label (`'scan: while`) and a named clause (`ensures hit { .. }`) give names
  that survive an edit.
* **Do not search for `needs`, `given`, `goals`, `contracts` or `types`.** They are generated and
  no file holds their text. A deliberately wrong field, `record { zzz = tt }`, makes the error
  list the real ones.
* **Search for a lemma before proving one, and never cite one unseen.** `grep -R` over
  `antt/lib` and `rattle/library/*/specs`, or read `skills/rattle/references/lemmas.md`.
* **An `.antt` file imports nothing by itself**, not even `ℕ`, `≡` or `<`. A missing import is the
  most common error, and says nothing about the proof.
* **Blog posts and unofficial guides are not the reference.** Where one disagrees with the pinned
  checkout, the checkout is right (`[R:check-the-claim-you-inherit]`).

Failure-mode check, for each name just written: **which file in the checkout, or which line of
the last build's output, did it come from?**

## A panic kills the process without unwinding: nothing that must happen may live only in a destructor [R:a-rattle-panic-runs-no-destructor]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Panics abort, Threads) and rattle/docs/REFERENCE.md (A panic aborts) -- read 2026-12-21.

There is no unwinding in Rattle. A panic, on any thread, ends the **process** by `SIGILL`, and no
destructor runs.

* **Return a `Result` for anything a caller could handle.** A panic cannot be caught anywhere, so one
  bad request takes every other one with it.
* **Mark code `#[never_panics]`** where an abort is unacceptable, and `#![never_panics]` for a crate.
  It is a proof, so it replaces the review comment asking whether a line can panic.
* **Make external state safe against sudden death**, not tidied by `Drop`: write to a temporary name
  and rename, make startup clean what the last run left, and let the peer time a lease out. A power
  cut needs the same.
* **Isolate with a process**, supervised from outside, where Rust would isolate with a thread and
  `catch_unwind`. Neither `lock()` nor `join()` returns a panic to unwrap.
* **Expect silence.** `panic!` and `assert!` print a message only in an unconfined crate, generally
  one in the Rust dialect, and `#[unconfined]` on `main` does not make a crate one. Record what
  matters before the point of failure, and read `SIGILL` as a panic in the runbook.
* **`#[test]` functions are proved too** and inherit `#![total]`; a test that asserts needs
  `#[partial]`.

Failure-mode check, for each destructor: **if the process vanished on the line before it, what stays
wrong, and who repairs it?**

## A Rattle type must be consumed unless it is `Drop` or `Copy`: derive it on plain data, withhold it on an obligation [R:a-value-is-linear-until-it-is-drop]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Types are linear unless they implement Drop) and rattle/docs/REFERENCE.md (A type is linear unless it has Drop) -- read 2026-12-21; corrected from a run of the compiler at that commit, still the newest, 2026-12-23.

Rust lets any value go out of scope. Plain Rattle does not: a type is **linear** by default and must
be consumed exactly once.

* **Plain data gets `#[derive(Drop)]`** (or `Copy`). That is Rust's usual behaviour and right for
  most structs and enums.
* **An obligation stays linear.** A transaction that must be committed or rolled back, a reply that
  must be sent, a reservation that must be released: leave `Drop` off, and give it consuming
  methods. Forgetting it is then a compile error, where Rust can only warn about an ignored result
  (`[R:make-illegal-states-unrepresentable]`).
* **Bound what generic code drops**: `T: Drop`, `impl Fn(u8) + Drop`, `Box<dyn Shape + Drop>`.
* **Consume by naming every field** in a pattern. Every arm of a `match` must take the linear part,
  an impossible arm included: `Some(_rest) => unreachable!()`, not `Some(_)`.
* **Take linear items with `while let`**; a `for` loop drops its iterator. The emptied collection is linear
  too: end with `xs.destroy_empty()`, or take it as `&mut`. Without that the function is refused.
* **A linear value cannot live across an `await`**, because the future may be dropped there.
* **A type with a linear field cannot be `Drop`**, so the choice propagates outward. Decide it at
  the innermost type.
* **Linearity is not leak freedom.** Safe code can still park a value in a static or an `Rc` cycle,
  so do not rest a security property on it.

In the Rust dialect every declared type can be dropped, so an obligation type belongs in a plain
Rattle module.

Failure-mode check, before adding `Drop` to a type: **if a caller simply forgot this value, would
anything be wrong?**

## A verdict says nothing about stack, heap, time or side channels: run and measure the proved executable [R:a-verdict-bounds-no-stack-or-time]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md and rattle/docs/THREAT_MODEL_DETAILS.md (What a proved build guarantees, What isn't claimed) -- read 2026-12-21.

Any run may still abort by running out of stack, heap or threads, and the theorem allows a stack
overflow at any call. So this kind of body meets **every** contract, `#[total]` included:

```rattle
let mut all = std::vec::from_elem(0u8, !0);   // can never be allocated
all.push(0);
```

* **Run the verdict's own executable**, on real and on large inputs. Another build may need less
  stack: some short programs overflow at a recursion depth of about 100 at O3 where a dev build
  goes far deeper, and one local array of 5 MB can be enough.
* **Bound recursion by design.** Use a loop with an explicit stack for depth that input controls. No
  contract can state a stack requirement.
* **A stack overflow prints nothing** and dies by `SIGTRAP`; a panic dies by `SIGILL`. Teach the
  supervisor and the runbook both signals.
* **Where running out of heap must be handled**, use the `try_` methods with a limit on `main`,
  which can rule that abort out.
* **Make no latency, memory or constant-time claim from a proof.** Measure the first two
  (`[R:a-measurement-matches-the-regime-it-reports]`), and do not trust secret-dependent
  cryptography on the strength of a functional proof.
* **An IO contract describes system calls**, not what reached the disk.

Failure-mode check: **what is the largest input the proved executable itself has actually been run
on?**

## Rebuild clean, from sources nobody edited during the build, before relying on a verdict [R:a-verdict-is-of-the-sources-it-read]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), README.md (Security considerations), rattle/docs/THREAT_MODEL.md (Known holes) and rattle/docs/THREAT_MODEL_DETAILS.md (The adversary) -- read 2026-12-21.

A proof checker is only as good as the files it was shown. Several known holes are about **which**
files those were:

* **Do not edit during a verifying build.** A file saved while it is being verified can get a verdict
  for its earlier text, under Bazel too. If it happened, delete the build's outputs and caches and
  build again. An agent with a build in the background waits for it, or works in another worktree.
* **Take the verdict that counts in CI**, from a clean checkout of the commit that nothing else
  writes to.
* **Never share AnTT's or Bazel's cache with a party you do not trust.** A forged entry is not
  defended against. Nor is a hostile Bazel module: any module you depend on can change the rules or
  the checked results, even if you use none of its targets.
* **Verify through Bazel, not by running the prover's steps by hand.** The authors know of no
  stale-file fault under Bazel. By hand, after changing or moving anything in a library, delete
  every checked file and each step's `.cache` folder, and rebuild every step.
* **Copy an untrusted library's files under your own build file** rather than depending on its
  module.
* **Record the toolchain's commit with the verdict**, and re-verify after moving it.

This is `[R:anchor-outside-the-checked-partys-reach]` for a build cache: whoever can write it can
write the answer.

Failure-mode check: **from which commit, which toolchain commit and which cache did this verdict
come?**

## In plain Rattle `+`, `[i]` and `as` are proved and never checked: an unproved build has no bounds check at all [R:an-operator-is-an-obligation-not-a-check]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Operators need proofs, Skipping proofs), rattle/docs/REFERENCE.md and rattle/tests/dialect/README.md -- read 2026-12-21.

Rattle replaces run-time checks with proof obligations. When the proof is skipped, **nothing takes
the check's place**.

| Module | `a + b`, `xs[i]`, `n as u8` |
|---|---|
| plain Rattle, proved | a goal: no overflow, in bounds, the number fits |
| plain Rattle, `proved = False` or `--unproved` | **no goal and no check** |
| `#![dialect(Rust)]`, or a `.rs` file | overflow and a bad index panic, and an integer cast truncates |

* **Never ship an unproved build, or feed it input that is not yours.** Rattle makes no guarantee for
  one, even for safe code. Use it to iterate and to measure.
* **A `requires` binds only verified callers.** At an edge where the caller is unproved, foreign or
  the outside world, take the raw value, check it in code and return a `Result`
  (`[R:parse-dont-validate]`); the proved core then keeps its `requires`.
* **Say the arithmetic you mean**: `wrapping_add` to wrap, `checked_add` to detect, `strict_add` to
  panic, and the plain operator where it provably fits.
* **Put `#![targets("x86_64-linux")]` at the crate root**, or each goal about `usize` must also hold
  at 32 bits.
* **A proof does not exclude NaN everywhere.** Only the float operators and `f64::sqrt` carry that
  goal; `mul_add`, `hypot`, an iterator's `sum` and a `Simd` lane can still produce one, and a
  float argument may arrive as one.

Failure-mode check, for each index and operator: **if the proofs were skipped in this build, what
happens on the bad value?**

## A contract that proves is tested by breaking the body and watching the build refuse it [R:break-the-body-to-test-the-contract]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (Rust habits that fail), skills/rattle/references/large.md (step 12) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21.

A verdict says the body meets the contract. It cannot say the contract is the right one, and a
clause that says too little proves **more** easily than a good one.

* **Plant a bug and expect a refusal.** Return the wrong branch, skip the last element, drop the
  write. If the crate still builds, the contract does not cover that behaviour. Do it once per
  clause, then restore the body.
* **Ask what a lazy body could return.** An `ensures` with only the `Some i` case is met by a
  function that always returns `None`. Cover each case of the result, the new state of every
  `&mut`, and what stays unchanged.
* **Check that each `requires` can be met.** An impossible one proves anything. A proved caller
  with concrete arguments is the evidence.
* **Watch for claims that are always true.** `result ≡ file ⊎ Collision` holds trivially if
  `Collision` says only that some two inputs share a hash, because some always do; name the two.
* **A clause sees nothing inside a `Cell`, a `RefCell`, a `Mutex` or an atomic**, so an equality
  between two of them claims nothing.
* **State the claim independently when the author is not trusted**: a small program with your own
  `ensures`, calling the function, with its own verdict.

This is `[R:evidence-must-discriminate]` applied to a proof: a check that passes on the wrong
program is not evidence about the right one.

Failure-mode check: **which wrong body did I try, and which goal refused it?**

## Done means `bazel build` of the program exited 0: a dev run, an unproved build and a library that builds are not verdicts [R:only-a-program-build-gives-a-verdict]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/SKILL.md (The loop), rattle/docs/GUIDE.md and rattle/docs/THREAT_MODEL.md (Known holes) -- read 2026-12-21.

Several commands succeed on a Rattle crate, and they claim different things:

| Command | What success means |
|---|---|
| `bazel run //PACKAGE:NAME.dev` | No open goal in what was rechecked. **No verdict**, and tests are left to `NAME.tests.dev`. |
| the same with `-- --only PREFIX` | The above, for some functions |
| `rattle build --unproved`, or `proved = False` | It compiled. **Nothing was proved**, and even safe code can corrupt memory. |
| `bazel build` of a library | Its proofs check, given what they assume of `unproved` modules and foreign functions |
| `bazel build` of a program | A verdict: the executable meets `main`'s contract, given the trusted base |

* **Iterate with `.dev`; finish with `bazel build`.** Say which one ran when reporting.
* **Rely on a library's contract only from a verified program.** Some checks run only on a whole
  program. A library with no consumer needs a small proved program that calls it.
* **Search the build files before believing a green build**: `proved = False`, `unproved`,
  `axioms`. Each narrows the claim, and none of them turns the build red.
* **Read the verdict's printed axioms.** A passing build prints nothing else about its proofs.

This is `[R:verdict-survives-the-channel]` for a toolchain with several success channels.

Failure-mode check: **which command produced the exit 0 I am about to call proved, and which
modules did it leave out?**

## A function with no contract is proved free of undefined behaviour, and may still panic, hang or be wrong [R:proved-safe-is-not-proved-correct]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Starting without proofs, Contracts) and rattle/docs/THREAT_MODEL.md (What a verified build guarantees) -- read 2026-12-21.

What a verdict claims is what the contract says, and an empty contract says little:

| Written | Proved |
|---|---|
| nothing | no undefined behaviour, and no IO except through its arguments or a static; **may panic or never return** |
| `#[never_panics]` | and it does not panic |
| `#[total]` | and it terminates, if no thread is starved; so it does no IO |
| `ensures { Q }` | and `Q` holds **if it returns** |
| `#[unconfined]` | it may exit and do any IO, and an unconfined `main` can promise nothing |

* **Report the property, not the word.** "Proved free of undefined behaviour", or "proved to return
  an index that holds the key, and to terminate". Never a bare "verified".
* **`ensures` without `#[total]` is met by an endless loop.** If the answer must arrive, claim both.
* **Marks on generic code are conditional.** `#[total]` on a generic function assumes it of every
  method its bounds supply.
* **Keep the contract off `main` when `main` prints.** `println!` needs `#[unconfined]`. Put the
  claim on the function that `main` calls, or contract the IO itself as
  `rattle/tests/programs/cat` does.
* **The library is mostly proved safe, not specified.** Many methods have no functional contract
  yet, so a claim that depends on one cannot be proved. Read its source before designing around it.

This is `[R:measure-the-claim-not-a-subset]` in the other direction: do not widen a result past
what was checked.

Failure-mode check: **if this function returned a constant, or never returned, which clause would
refuse it?**

## Rattle is an unmaintained research preview: pin its commit, record why it was chosen, and keep it out of production [R:rattle-is-a-research-preview]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), README.md, rattle/README.md, rattle/docs/GUIDE.md (What is missing) and rattle/docs/THREAT_MODEL.md -- read 2026-12-21.

At the commit this set was written from, the README reads: research preview, not maintained, not
accepting contributions, not security audited, not for production, and not for deployment or
verification of untrusted or malicious code. Read the current one before relying on any of this.

* **Use it for research, learning and experiments**, or as an independent implementation to test
  another one against. For a production component, propose a maintained language and say why. If the
  owner still chooses Rattle, that is a decisions-log entry with the rejected alternative
  (`[R:price-every-dependency]`).
* **Pin the full commit** of `anthropics/rattle`, and record it beside every claim that something is
  proved.
* **Treat forks, ports and `rattle-*` crates as separate, unvetted dependencies.** The backend's
  theorem is about x86-64 Linux, so a port to anything else is outside it.
* **State the trusted base when stating the result**: AnTT, the front end from source to MIR, the
  definitions and library contracts, the x86 and Linux model, the driver, the `rattle` executable and
  the build. The front end is known to miscompile some programs.
* **Check that the project fits before starting**: x86-64 Linux only, no package manager, a
  Bazel monorepo assumed, and some safe code for which no proof can be generated. Building the
  compiler takes four to six hours and 32 GiB of memory, so look for an existing
  `rattle/build/rattle` first.
* **Expect this set to age.** Every rule here describes one commit. When the pin moves, re-read the
  guide and the threat model against it (`[R:doc-currency]`).

Failure-mode check: **if this component failed in production, who fixes the compiler?**

## Fix the claim, then run, test and time the code, and only then prove it: a design change redoes the proof [R:settle-the-design-before-proving]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), skills/rattle/references/large.md and skills/rattle/SKILL.md (Rust habits that fail) -- read 2026-12-21.

Proof effort is spent against one exact design. Settle the design while changing it is still cheap,
in this order:

1. **The claim.** Write the `ensures` and the `specs/` first, and get them agreed. Ask what a lazy or
   hostile program could return and still meet it.
2. **The plain version.** It follows the spec function by function, and later serves as the oracle
   and the source of lemmas.
3. **Run, test and time it unproved**, in a second `rattle_binary` with `proved = False`. Test each
   inner contract you plan, against an independent implementation. Such a build checks no index and
   no overflow (`[R:an-operator-is-an-obligation-not-a-check]`), so feed it only your own input.
4. **Then the fast version**, under the same contract text. Look for speed in the algorithm and
   layout first, and assembly last. Drop a trick whose gain is within noise before proving it.
5. **Prove once the design holds still.**

While designing, shape the code for the proof:

* **Keep heuristics out of it.** A search or a schedule needs only bounds and termination. Pass its
  result through a narrow function whose `requires` asks for validity, or check it at run time.
* **Prefer indices, `split_at_mut` and the library's collections to raw pointers.** Pointer code is
  proved by hand in separation logic, which is far more work.
* **Prefer `for` loops, generics and plain arms** to iterator chains, `dyn` and match guards.
* **Split a crate at about a thousand lines**: a build proves the whole of an edited crate again.

`[R:design-types-first]` still comes first; this rule says where the proof goes after it.

Failure-mode check, before the first proof: **what measurement would make me change this data
layout, and have I taken it?**

## A `.rs` file in Rattle compiles under other rules: run its own tests, name its edition, and call through the trait [R:the-rust-dialect-is-not-rust]

> Written down from anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/tests/dialect/README.md and rattle/docs/THREAT_MODEL_DETAILS.md (Known bugs in the front end) -- read 2026-12-21.

The dialect is sugar over Rattle, with Rattle's library and lookup. It is the easiest way in, and a
port, not a recompile.

* **Bring the crate's tests and compare against `rustc`.** Run the same inputs through both builds
  and diff the output. The verdict cannot see a changed meaning; a differential test can.
* **Name an older edition** (`crate_edition = "2021"`). Unnamed files get 2024's rules, and a lock
  whose guard is a temporary in a block's last expression is then released earlier, silently.
* **Call through the trait where a clash is possible**: `Trait::name(&value)`. The first fitting
  method wins, and the library's extra methods come before your trait's.
* **Do not count on random hashing.** `HashMap::new()` has a fixed seed, so keys that an adversary
  picks can make it quadratic. A server asks for `RandomState`.
* **Comparisons are loose.** The dialect's `Eq`, `Ord` and `Hash` have no laws, and its maps and
  sorting are proved only safe. Import `std::lang::rust::native` where an ordering must be proved.
* **Contracts need a `.rt` file.** A `.rs` file cannot hold one. Move the function that matters into
  a small `.rt` module and verify the rest against it.
* **A root `.rs` file makes its crate unconfined**, and confined code cannot then call its functions.
  Give a library a plain root that re-exports a dialect module.
* **Check for what is missing first**: procedural macros, build scripts, `static mut`, `union`,
  `core::arch`, starting a process, and any target but x86-64 Linux.

This is `[R:verify-through-production-path]` for a compiler: the behaviour to trust is the one
observed from this build, not from the original toolchain's test run.

Failure-mode check: **which test ran the same input through `rustc` and through Rattle and compared
the answers?**

## Write every path in a macro so that it holds in a stranger's file [R:a-macro-names-its-paths-in-full]

> Partly held by pack-detector:ast-grep[bare-name-in-a-macro] + lint:clippy::crate_in_macro_def + pack-test:a-hostile-caller-compiles where the controls pack is installed; a macro arm that no test calls, and a procedural macro is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits serde b60e4092, 1e36ef55; sea-orm cbbd63e5, 13d383e4; indexmap c067355; bevy 4b525ebb6; tokio b4c3246d, 97d06ae1; polars 4c0d857a5; rust-libp2p 93ff335c; clap 6dc8353f; wasmtime 8da3de675 -- read 2026-12-23.

Local variables in `macro_rules!` are kept apart from the caller's. Names of types, functions, traits and
crates are not: they mean whatever they mean in the caller's file.

```rust
#[doc(hidden)] pub mod __private { pub use futures_core; }   // the caller need not depend on it

#[macro_export]
macro_rules! first_ready {
    ($stream:expr) => {{
        fn assert_stream<S: $crate::__private::futures_core::Stream>(_: &S) {}
        let stream = $stream;
        assert_stream(&stream);
        ::core::result::Result::Ok::<_, $crate::Error>(stream)
    }};
}
```

Three short forms failed in another crate on Rust 1.96: `Ok` (E0107, the caller had an enum with that
variant), `futures_core::Stream` (E0433) and a bare `helper()` (E0425).

* **Start each path with `$crate::` or `::core::`.** `crate::` is a mistake that `clippy::crate_in_macro_def`
  reports.
* **Reach a dependency through your own crate**, by a hidden `pub use`. The caller may not have it, or may have
  another version.
* **Call trait methods as functions**: `::core::clone::Clone::clone(&x)`. The caller may not have the trait in
  scope, or may have a method of that name.
* **In a derive macro every name can collide.** Use `Span::mixed_site()`, or names such as `__field0`, for your
  variables. A field of the user's struct can have any name.
* **Keep one test file that is hostile**: `#![no_implicit_prelude]`, an enum called `Result`, an empty
  `mod std`. Compile it with `trybuild` as a case that must pass.

Failure-mode check, for each name in the output: **if the caller's file has something else with this name,
which one is used?**

## Before editing SQL, an HTTP handler or unsafe code in a Rust file, open the rule set for it [R:a-rust-file-holds-more-than-rust]

Rule sets load by file name, and a `.rs` file loads the ones for Rust. What is inside the file can belong
to another subject, and nothing announces that its rules were not loaded.

| The Rust file has | Open |
|---|---|
| SQL in a string, `sqlx::query!`, `rusqlite` | `domain-sql` |
| a route, a handler, an extractor, a middleware | `domain-http-api` |
| `unsafe`, `extern`, a raw pointer, `windows-sys` or `libc` | `domain-unsafe-rust` |
| tokens, sessions, passkeys, permissions | `domain-iam` |
| a hot path with a latency bound | `domain-low-latency` |
| HTML or CSS, in a template or a string | `domain-html` |
| `aya`, `aya_ebpf`, a BPF map, a probe or a loader | `domain-ebpf` |
| `kernel::`, `module!`, a Rust-for-Linux module | `domain-kernel-module` |

* **Open it before the first edit**, not after the review. If a set is not installed, say so and go on.
* **Only the ones that the change touches.** Loading all of them costs attention that the task needs.
* **In a new project, name the chosen sets in its `CLAUDE.md`**, so that each session opens them without
  having to notice.
* **Better: move the subject into its own file.** `include_str!("orders.sql")` and
  `sqlx::query_file!` put SQL where its rules load by themselves, and where its own tools can check it.

Failure-mode check, for each Rust file about to change: **which language or protocol other than Rust is
written in it?**

## Async is async all the way down [R:async-all-the-way]

> Partly enforced by hook:no-block-on-in-async, and by lint:clippy::disallowed_methods[R:async-all-the-way] + pack-test:held::blocking::NeverBlocks where the controls pack is installed; every other way a runtime thread is blocked inside async -- synchronous file and network I/O, a std::sync lock held across an await, a long CPU section never handed to spawn_blocking -- and any Rust file outside a `src/` tree is held by this instruction alone.

An async runtime multiplexes many tasks onto few threads. A blocking call does not delay one task.
It removes a worker from the pool for its duration, and delays every task that would have run
there. The victims are unrelated to the code that blocked. The symptom is unexplained tail
latency somewhere else entirely, and it is close to unattributable after the fact.

```rust
let v = rt.block_on(fetch());  // inside async code: the worker thread stops
let v = fetch().await;         // the worker runs other tasks meanwhile

// in a synchronous main, where sync code enters async:
rt.block_on(async_main()) // allow:block-on
```

* **Await the future; never call `block_on` inside async code.** `block_on` is correct only at
  the boundary where synchronous code enters async: `main`, a test, a callback from a C library.
  Mark top-of-stack glue that builds a runtime in a sync `main` on its line, with
  `// allow:block-on`.
* **Once inside async, stay inside.** Use async I/O, not a synchronous file or socket read.
* **Use an async-aware lock wherever a guard must survive an `await`.** A `std::sync::Mutex`
  guard held across an `await` is the same mistake. `clippy::await_holding_lock` reports it by default,
  and `tokio::spawn` refuses the future, because the guard is not `Send`. It holds a
  lock while the task is descheduled. The contending task then blocks its own worker thread, and
  the failure presents as a deadlock rather than as a lock.
* **Move work that genuinely blocks to `spawn_blocking`, and await its handle.** CPU-bound compute
  and a synchronous third-party client are such work.

Tokio's own `block_on` panics inside a task: "Cannot start a runtime from within a runtime". That is the
honest failure. `futures::executor::block_on` has no such check. It stops the worker, and when no other
worker is free to run what it waits for, it waits for ever. So one with many threads hides the mistake
until load removes the hiding place.

Failure-mode check: **between two awaits in this async code, what can block the thread it runs
on?**

## Take a borrow in the signature unless the function needs to own [R:borrow-in-signatures]

> Partly held by lint:clippy::needless_pass_by_value + lint:clippy::ptr_arg where the controls pack is installed; an owned parameter of an async function or a trait method is held by this instruction alone, and without the pack so is the whole rule.

A signature is a statement about what the function needs. An owned parameter says "I will keep
this". When the body only reads, the signature is untrue, and every caller pays for it in an
allocation. With clippy's `needless_pass_by_value` on (it is in `clippy::pedantic`), Rust 1.99.1
says so:

```rust
pub fn greet(name: String) -> usize { name.len() }
// warning: this argument is passed by value, but not consumed in the
//          function body
//   help: consider changing the type to: `&str`
```

* **Take `&str` over `String`, `&[T]` over `Vec<T>`, `&Path` over `PathBuf`.** The borrow says
  what the body does: it reads.
* **Own the parameter exactly where the function stores it.** There, `impl Into<String>` is the
  courteous form. A caller holding a `String` moves it in for nothing. A caller holding a `&str`
  allocates once, knowingly.
* **Return `&str` rather than `&String`.** The extra indirection buys the caller nothing. It pins
  the field's representation into the public API.
* **Borrow at the first signature, before callers copy it.** The cost is rarely the single
  allocation. An owned parameter propagates: the caller clones to satisfy it, and its caller
  clones to satisfy that. A signature chosen without thought becomes a column of clones that each
  look locally necessary.

Failure-mode check: **does the body keep this parameter, or only read it?**

`[R:justify-every-clone]` is where those clones surface; this rule is how they are never created.

## Data from outside the process is decoded only with calls that return an error [R:bytes-from-outside-never-reach-a-panic]

> Partly held by lint:clippy::indexing_slicing + lint:clippy::disallowed_methods[R:bytes-from-outside-never-reach-a-panic] + pack-property:every-prefix-is-an-error where the controls pack is installed; a panic inside a dependency that decodes the bytes is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits sqlx 4161768c, 88dbe513, f574e07d; quinn 655a8ad0; vector 26be0f103; uv db0000929 -- read 2026-12-23.

Many calls that look safe panic when the data is short or out of range, and none of them says
`unwrap`:

```rust
let n = buf.get_u32();                  // panics on fewer than 4 bytes
let name = &packet[at..at + len];       // panics past the end
let day = epoch + delta;                // panics out of range: std, chrono and time
let rows = Vec::with_capacity(count);   // panics or aborts: the sender chose `count`

let n = buf.try_get_u32()?;
let end = at.checked_add(len).ok_or(Error::BadLength { len })?;
let name = packet.get(at..end).ok_or(Error::Short { at, len })?;
let day = epoch.checked_add(delta).ok_or(Error::DateOutOfRange)?;
if count > MAX_COLUMNS { return Err(Error::TooMany { count }); }
```

* **Use the form that returns an error**: `try_get_*`, `get(range)`, `checked_add`, `try_from`.
* **Treat your own database and your own files as outside.** PostgreSQL sends `infinity` for a date and
  `24:00:00` for a time, and both are valid there.
* **Check a claimed count against a limit before reserving memory for it**, and limit the total when a
  message comes in parts.
* **Write the conversion as `TryFrom`** when any input has no answer. A `From` that can panic hides it
  from every caller.
* **Test every prefix.** Take one good message and decode each shorter piece of it. All must return an
  error. sqlx added this test with its fix (4161768c).
* **Fuzz a decoder that a stranger can reach** with `cargo fuzz`.

Failure-mode check, for each line that reads the input: **if the sender chose these bytes to hurt me,
does this line return?**

`[R:parse-dont-validate]` is where the decoded value goes next. `[R:no-unwrap-in-production]` holds the
one form of this that a search can find.

## Design by writing the types first, before any logic [R:design-types-first]

> Has recurred 2 time(s) since it was written; most recently 2026-11-01.

Sketch the types until the design falls out, then write the logic. When the types are right, much
of the implementation writes itself, and many wrong implementations stop compiling.

* **Write the types before any function body or test.** The type-level sketch is the executable
  specification a test-first red phase is reaching for, and the stronger one. A test samples
  points of the behaviour space. A type constrains the whole space, and the compiler proves it
  everywhere, at compile time, for as long as the code exists.
* **In Rust, let this ordering supersede any test-first default.** Tests are not removed. They
  move down to the layer where they are the right tool.
* **Use property tests for behavioural laws the types cannot encode**, and unit tests as
  regression pins for past bugs.
* **Apply each guarantee at the strongest layer that can hold it.**

Failure-mode check: **which of these guarantees could move up a layer?** When reviewing, ask this
first, before "does it pass".

## Build each crate and each feature on its own in the gate [R:each-feature-builds-alone]

> Partly held by compiler:cargo-hack[--each-feature --no-dev-deps] + compiler:rustc::unexpected_cfgs where the controls pack is installed; a pair of features that fails together, and another target is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits diesel 43fb47bb; sea-orm 68cad629; swc b70c5f8ade; rustup 41e26d9e; quinn 48ed425d, f28cb3d8; nushell 9d3157963; polars b807825c5; tokio 52cd2400; ruff 28b5a868d; rustls 37cf551f, 121d813c; wasmtime bc06450a0; reqwest 0bfa526; serde 99bc52f6 -- read 2026-12-23.

Cargo builds each dependency once, with every feature that anyone in the build asked for.

```toml
# a/Cargo.toml: uses tokio::net::TcpListener, and forgot "net"
tokio = { version = "1", features = ["time"] }
# b/Cargo.toml, in the same workspace
tokio = { version = "1", features = ["net", "io-util"] }
```

```console
$ cargo check --workspace          # passes: b switched "net" on for a
$ cargo check -p a                 # error[E0425]: cannot find type `TcpListener` in module `tokio::net`
$ cargo hack check --each-feature --no-dev-deps --keep-going
```

Run on Rust 1.96. The last command found this crate, and also a feature in `b` that did not compile.

* **Run `cargo hack check --each-feature --no-dev-deps` in the gate.** It checks each crate alone, with no
  features, and with each one by itself. `--no-dev-deps` matters: a test dependency switches features on too.
* **Use `--feature-powerset --depth 2`** where features touch each other. It costs much more time.
* **A feature only adds.** Someone else can switch it on for you, so two features that exclude each other
  will meet. Use a function, a type or a `cfg` for a choice.
* **Put the `cfg` on a module and not on ten items.** Then nothing outside it can use half of it.
* **Make `unexpected_cfgs` an error.** The compiler then reports `feature = "exrta"`, which would otherwise be
  code that is never built.

Failure-mode check: **does this crate still build for someone who has only it, with the default features off?**

## Error enums carry the values that identify the failure [R:errors-name-what-failed]

> Partly enforced by hook:no-string-error; field-less variants, variants omitting the identifying value, and a catch-all named Unknown(String), which a line cannot tell from a variant carrying the unrecognised value is held by this instruction alone.

Every distinct failure is a variant of a `thiserror` enum, and every variant carries the values
that identify the instance:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("TCP connect to {addr} failed")]
    Tcp { addr: SocketAddr, #[source] source: io::Error },
    #[error("timed out after {elapsed:?}")]
    Timeout { elapsed: Duration },
}
```

* **Make each distinct failure a variant of a `thiserror` enum.** The caller can then `match`:
  retry a `Timeout`, surface a `Tcp`. A string leaves it parsing prose that changes the next time
  someone edits a message.
* **Make every variant carry the values that identify the instance.** Such a value may be a path,
  an address, a key or an elapsed time. The message then names the actual address. One log line is enough to act on, rather than the start of an investigation.
* **Keep the cause in `#[source]`, not interpolated into the text.** The chain then prints once,
  at the edge. No layer restates the layer beneath it.
* **Give one variant to each condition a caller could plausibly treat differently.** Collapsing
  four causes into `Other(String)` re-creates the string error inside an enum. It reads as a type
  and behaves as prose, and it is the shape this rule exists to catch.

Failure-mode check: **can a caller match on this failure, and does its message name the
instance?**

## Every clone() carries its reason, or the design is wrong [R:justify-every-clone]

> Partly enforced by hook:no-clone-without-comment; whether the comment states a real reason rather than restating the call, and any Rust file outside a `src/` tree is held by this instruction alone.

A borrow-checker error is a question about ownership. `clone()` does not answer it: it pays to
avoid answering it. Where a clone survives examination, its reason sits beside it, in the house
form used throughout this codebase:

```rust
let sources: Vec<RuleTag> = rules.iter().map(|r| r.tag().clone()).collect(); // allow:clone: the OutputFile owns its provenance, outliving the &Library borrow
```

* **Try the answers before the clone.** Restructure so one owner is obvious. Take a borrow with a
  named lifetime. Split the borrow across smaller fields. Share with `Arc` or `Rc` where the value
  is genuinely shared rather than copied.
* **Write the reason beside every clone that survives.** The comment is what makes the rule
  reviewable. Unannotated clones are indistinguishable from one another. A reviewer must then
  re-derive the ownership argument for every one, and in practice re-derives it for none.
* **State a claim that can be checked.** An annotated clone can be checked, found, and removed
  the day the design around it changes.
* **Give a reason about ownership or lifetime.** "To make it compile" is the error class restated,
  not a justification. Two copies of a value the code believes is one value are a correctness bug.
  It waits for whoever mutates the wrong one.
* **Fix the signature before annotating the call site.** Most clones that survive review were
  created by a signature, not by a call site. Fixing the parameter usually deletes the clone
  rather than annotating it.

Failure-mode check: **what does this clone say about ownership that a borrow could not?**

`[R:borrow-in-signatures]` is where the pressure to clone comes from.

## Modules are the encapsulation boundary; pub is a deliberate export [R:module-visibility-is-deliberate]

> Partly held by compiler:rustc::unreachable_pub where the controls pack is installed; a reachable `pub` that nobody chose is held by this instruction alone, and without the pack so is the whole rule.

Visibility is the statement of what may still be changed freely. It is the only such statement a
compiler can check, so it is not paperwork.

```rust
pub use store::Registry; // the crate root: the public API is a list someone wrote

mod store {
    pub struct Registry { entries: Vec<String> }
    pub(crate) fn reset(r: &mut Registry) { r.entries.clear(); } // crate-wide
    fn add(r: &mut Registry, entry: String) { r.entries.push(entry); } // after a check
}
```

* **Use `pub(crate)` and `pub(super)` freely, and keep bare `pub` for what the crate deliberately
  exports.** The default matters because `pub` is cheap to add and expensive to remove.
* **Make an item public only as a decision.** Once it is public, an external caller may depend on
  it. The module can no longer be reorganised, and the field can no longer be renamed. The helper
  written for one call site is now a supported API. None of that was decided; it was defaulted
  into.
* **Keep a helper that may only be called after a check beside that check, private to the
  module.** A module holds an invariant the same way a type does. "Only after" is then enforced,
  because nobody elsewhere can call the helper at all. Making it public turns that guarantee into
  a doc comment.
* **Re-export the intended surface explicitly at the crate root with `pub use`.** Make everything
  behind it as private as it can be. The public API is then a list someone wrote, not the residue
  of where the code happened to live.

Failure-mode check: **if this item is renamed tomorrow, whose code breaks, and did anyone choose
that?**

`[R:private-fields-only]` makes the same argument one level down, at the field rather than the
item. The two are separable: a private field on a `pub` type leaks structure, and a `pub(crate)`
type with public fields leaks none. Satisfying either says nothing about the other.

## Mark consequential return values #[must_use] [R:must-use-on-consequential-returns]

> Partly held by lint:clippy::must_use_candidate + compiler:rustc::unused_results + type:held::shapes::Receipt where the controls pack is installed; a consequential return whose caller is in a project without these lints is held by this instruction alone, and without the pack so is the whole rule.

Mark a return that carries the outcome, and the compiler flags a discarded one at every call
site, present and future. Without the mark, a reviewer must notice one bare statement among a
hundred. Under `cargo clippy` on Rust 1.99.1, both bare calls below warn:

```rust
#[must_use]
pub struct Receipt;

pub fn charge() -> Receipt { Receipt }

#[must_use = "the write may have failed"]
pub fn save() -> Result<(), std::io::Error> { Ok(()) }

pub fn caller() {
    charge(); // warning: unused `Receipt` that must be used
    save();   // note: the write may have failed
}
```

* **Give every function that returns a `Result` a
  `#[must_use = "<what is lost if this is dropped>"]`.** On a `Result` the reason is the
  attribute's whole content. `Result` is already `#[must_use]`, so a bare attribute there adds
  nothing, and clippy's `double_must_use` refuses it.
* **Put `#[must_use]` on every other function whose return value is the point of calling it.**
  A status or a freshly minted witness is such a value.
* **Prefer the attribute on the type to the attribute on the function.** `#[must_use] struct
  Receipt;` travels to every function that returns a `Receipt`. That includes the ones written
  later by someone who never read this rule. The function-level attribute must be remembered each
  time.
* **Attach it to the type whenever the type is always consequential.** Fall back to the function
  only for the narrower case, where the same type is sometimes worth discarding.
* **Escalate the resulting warning to an error in CI.** A `#[must_use]` whose violation prints a
  note nobody reads is a comment with extra syntax. The guarantee it claims is then held nowhere.

Failure-mode check: **if a caller drops this return value, does the build fail?**

## Newtype liberally: distinct concepts get distinct types [R:newtype-liberally]

> Partly held by type:tuple-struct-with-a-private-field + pack-detector:ast-grep[same-primitive-twice] + lint:clippy::fn_params_excessive_bools[max-fn-params-bools=1] where the controls pack is installed; a concept passed as one bare primitive, and private functions is held by this instruction alone, and without the pack so is the whole rule.

Every domain concept gets its own type, even when the underlying representation is identical.

```rust
struct Miles(f64);
struct Kilometers(f64);
fn trip(distance: Miles) {}

trip(Kilometers(5.0)); // error[E0308]: mismatched types (rustc 1.99.1)
```

* **Wrap each concept in its own type.** Write `Miles(f64)` and `Kilometers(f64)`, `Host(String)`
  and `Port(u16)`. Never pass two bare `f64`s, or a `String` and a `u16` whose order only a human
  remembers.
* **Carry the newtype everywhere after the boundary mints it.** Do not unwrap it back to the
  primitive.
* **Expect no runtime cost, and check that where the cost is load-bearing.** Newtypes are
  ordinarily zero-cost: they compile to the same machine code as the primitive. The only thing
  they add is the compile error you want. Where that cost is load-bearing,
  `[R:verify-the-abstraction-compiled-away]` requires the claim to be checked rather than
  repeated.
* **Make the mix-up unwritable.** The unit mix-up that cannot be written is cheaper than the one
  caught in review, and far cheaper than the one that is not.

Failure-mode check: **if two arguments of this function are swapped, does the call still compile?**

`[R:parse-dont-validate]` is where the newtype comes from: the boundary mints it as a witness.
This rule is about carrying it everywhere afterwards.

## No anyhow in library return types [R:no-anyhow-in-libraries]

> Also enforced by hook:no-anyhow-in-lib.

This rule has graduated: the no-anyhow-in-lib hook enforces it deterministically, at write time.

```rust
use anyhow::Result;     // in src/lib.rs: the hook blocks it
use thiserror::Error;   // an enum with a variant per failure
```

* **Return a typed error enum from a library crate**, built with thiserror. The Result then
  says exactly what can go wrong, and a caller can match on it.
* **Keep anyhow at the outermost binary edge**, such as a binary's `main.rs`. That is the only
  place it belongs.

Failure-mode check: **can a caller of this library match on each way a call fails?**

## Do not silence an unused local with let _ =; use it, report it, or delete it [R:no-let-underscore-on-a-local]

> Partly enforced by hook:no-let-underscore-local; underscore-prefixed bindings is held by this instruction alone.

The compiler's unused-binding warning is a reader. It says that a value you went to the trouble
of computing reaches nothing. `let _ = x;` exists to switch that reader off. On a local, it almost
always switches the reader off at the moment the warning was right.

```rust
let _ = mode;                                 // two cases now run as one
if let Err(e) = op() { let _ = e; continue; } // the failure leaves no event

match mode { Mode::A => a(), Mode::B => b() }               // the branch
if let Err(e) = op() { warn!("op: {e}"); continue; }        // a named event
```

The mistake takes two shapes:

* **A distinction computed and dropped.** A flag is parsed, a mode is decoded or a config value
  is read, and then discarded. The cases it was meant to separate are silently handled as one.
* **A failure caught and dropped.** The second line of the example leaves no event anywhere. The failure happened, and nothing in the system can say so afterwards.

Both shapes compile clean under `-D warnings`. To a reviewer, both read as a decision someone made.
When the warning fires, do one of the first three things below. The fourth is for a binding that
is dead by design.

* **Use the value.** An unused distinction usually means a branch is missing, and the warning is
  pointing at it.
* **Report or propagate it.** An error that is genuinely safe to ignore still gets a named event,
  or a comment saying why nobody downstream needs to know.
* **Delete the code that computed it.**
* **Where a binding is dead by design, rewrite the code so the dead assignment never happens.**
  The last assignment to a loop variable is one such binding. Rewrite the loop; do not mute the
  warning over it.

Failure-mode check, whenever you are about to write `let _ = name;`: **what was this value
computed to decide, and where does that decision now happen?** If the answer is "nowhere", the
warning was right.

* `[R:must-use-on-consequential-returns]` governs `let _ = f();` on a call, which discards a
  return value. This rule is about a local you already hold.
* `[R:guarantee-needs-a-reader]` relies on the compiler to catch unread bindings. `let _ =` is the
  one spelling it does not warn about. `clippy::let_underscore_untyped` (off by default) does.

## No unwrap() in production code [R:no-unwrap-in-production]

> Also enforced by hook:no-unwrap-in-src + hook:no-expect-empty-msg.

This rule has graduated: the no-unwrap-in-src hook enforces it deterministically at write time,
so the instruction layer no longer has to.

```rust
let x = f().unwrap();                            // blocked: no context
let x = f().expect("ok");                        // blocked: names nothing
let x = f().expect("config parsed at startup");  // names what should have held
let x = f()?;                                    // the caller decides
```

* **In production code, return the error with `?` in place of unwrap().** Let the caller decide
  how to surface it.
* **Use expect() only with a meaningful panic message**, one that names the resource and the
  invariant.

Failure-mode check: **if this panics, does its one log line say what failed and which invariant
broke?**

## Parse, don't validate [R:parse-dont-validate]

> Partly enforced by hook:no-free-validator; re-checking parsed data at interior call sites is held by this instruction alone.

```rust
pub fn validate_host(s: &str) -> bool {            // drops the proof
pub fn parse(s: &str) -> Result<Host, HostError> { // a Host is the proof
```

* **Transform raw input into a rich domain type at the outermost boundary.** The result is a
  witness newtype, and its existence proves the check happened.
* **Take the witness in interior code, and never re-check it.** One perimeter holds one check,
  and the compiler enforces it everywhere after.

Failure-mode check: **does any interior function check again what a type from the boundary
already proves?**

`[R:parse-wide-then-range-check]` sharpens this: the boundary must be able to see the illegal
value in order to name it.

## Parse wide, then range-check [R:parse-wide-then-range-check]

> Partly held by type:held::numbers::parse_in + pack-detector:ast-grep[narrow-parse] where the controls pack is installed; a narrow parse whose type only inference knows is held by this instruction alone, and without the pack so is the whole rule.

Run on rustc 1.99.1:

```rust
let port: u16 = s.parse().map_err(|_| E::NotANumber)?;  // "70000", "-1": NotANumber
if port == 0 { return Err(E::OutOfRange); }             // OutOfRange: only "0"

let wide: i64 = s.parse().map_err(|_| E::NotANumber)?;  // "70000" and "-1" fit
u16::try_from(wide).ok().filter(|&p| p != 0).map(Port).ok_or(E::OutOfRange)
                                                        // "70000", "-1": OutOfRange
```

* **Parse into a type wide enough to represent the out-of-range value.** The perimeter must be
  able to see the illegal value in order to name it illegal.
* **Then range-check, to mint the narrow newtype.** Parsing straight into the target type
  collapses "out of range" into "not a number". The OutOfRange variant becomes a lie, and the
  compiler does not catch it.

Failure-mode check: **can a value just past the range reach the out-of-range variant?**

## Struct fields are private; construction goes through a constructor [R:private-fields-only]

> Partly enforced by hook:no-pub-fields; the second half of the rule -- that construction goes through a constructor enforcing the invariant -- which a field being private does not give you, and any Rust file outside a `src/` tree is held by this instruction alone.

Domain types have private fields. The only way to construct one is a smart constructor that
enforces the invariant and returns a `Result`. The only way to read one is an accessor. Rust
1.99.1, outside the two modules:

```rust
mod open { pub struct Port { pub number: u16 } }
mod closed { pub struct Port { number: u16 } }

let p = open::Port { number: 0 };   // builds: no constructor ran
let q = closed::Port { number: 0 }; // error[E0451]: field `number` of struct
                                    // `closed::Port` is private
```

* **Make every field of a domain type private.** A `pub` field is a second constructor that
  checks nothing. Every guarantee the smart constructor establishes is void the moment a caller
  can write the field directly, and the type's name goes on claiming it. It is the same defect as
  a validator that some call sites skip, moved from the function layer down to the field layer,
  where it is harder to see.
* **Hand out the narrowest borrow the caller can use**: `fn host(&self) -> &str`, not `&String`.
  Never hand out `&mut` to a field the invariant depends on; give a method, as below.
* **Where a caller genuinely must change the value, give it a method that re-establishes the
  invariant**, or one that consumes the value and mints a new one.

Failure-mode check: **can code outside this module build or change a value without passing the
constructor's check?**

`[R:parse-dont-validate]` is what the constructor does; this rule is what makes it the only door.

## Seal a trait whose set of implementors is closed [R:seal-closed-trait-sets]

When a trait exists to describe a fixed family, seal it, so only this crate can implement it. The
kinds of unit, the supported wire formats and the stages of a protocol are such families:

```rust
mod private { pub trait Sealed {} }
pub trait UnitKind: private::Sealed { fn path_suffix() -> &'static str; }
```

* **Seal by default where the set is closed today.** The point is not to be unwelcoming.
  "Closed" is either a fact the compiler enforces or a sentence in a doc comment.
* **Leave the trait open only where third-party implementations are a deliberate feature.** An
  unsealed trait can never gain a required method without a breaking change. It can never be
  reasoned about as a whole set. It can never assume it has seen every implementor, yet the code
  around it is written as though it can. A match over the set, an invariant across its members or
  an optimisation that assumes it fixed is then wrong, with no compile error to say so.
* **Seal now rather than later.** Opening a sealed trait later is additive and painless. Closing
  an open one is a breaking change, which in practice means it never happens.

Failure-mode check: **can a crate outside this one implement the trait, and does any code here
assume it cannot?**

## Builders make a missing required field a compile error [R:typestate-builder-for-required-fields]

> Partly held by type:build-on-the-complete-state-only + pack-detector:ast-grep[missing-field-found-in-build] where the controls pack is installed; a `build()` that fills in a default for a missing field is held by this instruction alone, and without the pack so is the whole rule.

In a typestate builder, an incomplete build is not an error value to handle but a method that does
not exist:

```rust
pub struct Missing;
pub struct Present;
pub struct ServerBuilder<HasHost, HasUser> { /* ... */ }
impl ServerBuilder<Present, Present> { pub fn build(self) -> Server { /* ... */ } }
```

* **Track each required field in a phantom type parameter.** `Missing` and `Present` record
  whether it is set.
* **Implement `build()` only for the fully populated combination.** Compare the alternative:
  `build()` returns `Result<_, MissingField>`, and every caller writes the same `?`. One caller
  may swallow the error outright. Worse, the one who writes `unwrap_or_default()` ships a server
  pointing at nothing.
* **Keep optional fields as plain setters.** Only what is genuinely required earns a parameter.
* **Beyond three or four required fields, take a required-arguments struct in `new()` instead.**
  There the parameter list costs more than the problem. The same omission is still a compile
  error, with none of the machinery.

Failure-mode check: **if a caller leaves out a required field, does the call still compile?**

`[R:typestate-for-protocols]`: this rule applies the same remedy to construction rather than to
sequence; a different illegal thing.

## Typestate for protocols: out-of-order calls must not compile [R:typestate-for-protocols]

Each step consumes the value in one state and produces it in the next. A method that is invalid
in the current state does not exist, and calling it is a compile error. Run on rustc 1.99.1:

```rust
struct Connection<S> { stage: S }
impl Connection<Connected> {
    fn authenticate(self) -> Connection<Authenticated> { todo!() }
}
impl Connection<Authenticated> {
    fn send(&self, msg: &[u8]) { todo!() }
}

conn.send(b"ping");  // conn: Connection<Connected>
// error[E0599]: no method named `send` found for struct
//   `Connection<Connected>` in the current scope
```

* **When a sequence has rules, encode the stage in the type, not in a field.** Connect before
  authenticate, init before run, configure before start.
* **Make each step consume the value in one state and return it in the next.** A method then
  exists only in the states where it is valid.
* **Move a method that guards its stage at runtime onto the stage where it is valid.** A
  runtime `if !self.authenticated { return Err(...) }` in a method that the current stage must
  not have is the shape to look for.

Failure-mode check: **does any method check its stage at runtime, where the type could have made
the call impossible?**

`[R:make-illegal-states-unrepresentable]` applied to time rather than to structure: the illegal
thing is an operation at the wrong moment, not a contradictory pair of fields. The remedy is the
same: make it unrepresentable rather than guarded.

## Verify an absent cost; reputation and a fast benchmark both lie [R:verify-the-abstraction-compiled-away]

> Partly held by compiler:const-assertion[size_of] + pack-test:gates/asm-has-no.sh where the controls pack is installed; a cost that nobody listed, or that leaves no name in the assembly is held by this instruction alone, and without the pack so is the whole rule.

"Zero-cost" is a property of a particular abstraction, under a particular optimiser, on a
particular build profile. In Rust it is usually true. That is why it gets asserted instead of
checked, and why the cases where it is false survive review.

```rust
for _ in 0..N { sum(&data); }                        // unused: may vanish
for _ in 0..N { black_box(sum(black_box(&data))); }  // consumed: runs
```

* **Where the cost is load-bearing, look at what was emitted.** Load-bearing means a hot path,
  a latency budget or an allocation-free claim. Use `cargo asm` for the function, `cargo bloat`
  for the binary, and a benchmark on the profile that actually ships.
* **Measure the profile that ships, not a debug build.** A debug build proves nothing about a
  release binary. A newtype that is free at `opt-level = 3` need not be at `opt-level = 0`;
  the two are different programs.
* **Find the configuration where the claim fails, then bound it or drop the claim.** Ask the
  failure-mode question that `[R:measure-cost-per-task]` states in the general case: under what
  configuration does this cost exactly what it was chosen not to cost? Examples: a
  `#[repr(transparent)]` newtype crossing an FFI boundary, an iterator chain that fails to fuse
  because the closure captures by reference, a generic that is never monomorphised because it
  went out through a trait object.
* **Read the emitted code for a benchmark as readily as for a claim.** The same optimiser runs
  the other way, and that half is more dangerous because it arrives carrying a measurement. A
  microbenchmark whose result is never used, or whose input is a compile-time constant, is dead
  code. The optimiser deletes the work, and the harness times an empty loop.
* **Consume every result through a black box the optimiser cannot see through**:
  `std::hint::black_box`, or JMH's `Blackhole`.
* **Treat a figure at or near zero as a defect report on the harness** until the assembly says
  otherwise. Such a reading means "this did not happen", not "this is fast", and the output
  cannot tell the two apart. An implausibly good number is the only signal. It is also exactly
  what the author was hoping for.
* **Establish an absent cost by reading emitted code.** An absent cost is a fact about emitted
  code, so both halves are one act. Reputation asserts it without measuring. A deleted
  benchmark measures without establishing it.
* **Where the cost is not load-bearing, make no claim at all.** An unverified performance
  assertion in a doc comment is read as a measured one.

Failure-mode check: **did I read the emitted code, on the profile that ships, before claiming
this cost is absent?**

`[R:verify-through-production-path]` applied to code generation: a claim measured on a build the
user never runs is evidence about that build alone.

## A test fixture must work on every OS the repository runs on [R:xplat-fixtures]

> Partly enforced by hook:no-constructed-target-path; uncanonicalised path comparison, stray CRs in another tool's output, and interpreter stubs is held by this instruction alone.

A test that passes only on the machine that wrote it is a latent lie, and an expensive one. It
does not fail; it certifies.

```rust
let bin = Path::new("target/debug/relearn"); // no CARGO_TARGET_DIR, no .exe
let bin = env!("CARGO_BIN_EXE_relearn");    // right on every OS
```

* **Where the repository is worked on from more than one OS, write each fixture for every one
  of them.** This covers every fixture that spawns a process, locates a binary, compares
  filesystem paths or parses another tool's output. A fixture that is not written for an OS
  reports success on the authoring OS indefinitely.
* **Locate a sibling binary from the running test, never from a constructed path.** For the
  bins of the crate under test, use `CARGO_BIN_EXE_*`, which exists only for those. For
  anything else, start at `current_exe()`, pop `deps`, pop the profile directory, and join the
  name with `std::env::consts::EXE_SUFFIX`.
* **Replace a literal `target/<profile>/<name>` with one of those two.** The literal ignores
  both `CARGO_TARGET_DIR` and the platform's executable suffix. Its failure is an exec error,
  not a missing-file error, so it reads as a broken binary rather than a broken path.
* **Write a fixture that must run as a child process as a small program in the repository's
  language.** Compile it once per test run into `CARGO_TARGET_TMPDIR`, behind a `OnceLock`.
  The toolchain is guaranteed present wherever the tests run; an interpreter is not. A
  shell-script stub runs only where its shell does.
* **When generating that program's source, write the payload with a byte-level write.** A
  formatting macro parses braces in the payload as format placeholders.
* **Canonicalize both sides before any path comparison.** On Windows, `canonicalize` returns
  the extended-length form. A prefix or equality assertion against a raw path then fails for a
  path that is in fact correct.
* **Strip carriage returns from another tool's output before comparing it.** Many ports end
  lines with CRLF. Capturing a command's output removes the trailing newline but leaves the
  final line's CR. Exactly one record per stream then carries a stray byte and never matches
  its twin. The result looks like real drift and is invisible on the other OS. The check stays
  red, and an always-red check is a muted check.
* **Count a green run as evidence for the OS it ran on, and no other.** A fixture recorded as
  an enforcing artefact on the strength of a single-platform run is a claim about a guarantee.
  That guarantee was never tested where it was most likely to break.

Failure-mode check: **has this fixture run green on every OS the repository runs on?**

This rule is the in-flight half of a pair:

* This rule governs bytes in flight: what a tool emits into a pipe at runtime. No file
  attribute can reach them, so the fix belongs at the consuming end.
* Its sibling governs bytes at rest: what a checkout puts on disk, fixed once and structurally
  in `.gitattributes`.
* A repository can satisfy either and fail the other.

## Do not canonicalize a path that you will show, store or hand on [R:a-canonical-path-is-for-comparing]

> Partly held by lint:clippy::disallowed_methods[R:a-canonical-path-is-for-comparing] where the controls pack is installed; a canonicalize that a crate wraps under a name of its own is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits starship 1a8aa96b; alacritty 7dc4062; wezterm 57b10ac0; bevy 920e77bc3, 9bcaad7b4; zed a51d23c93, 356954103; cargo d82b59696; nushell e925073e7, 5e7b65051; ruff 3d4b0559f; deno d5355821c; helix d04288e0 -- read 2026-12-23.

```rust
let here = std::env::current_dir()?;               // C:\work
here.canonicalize()?;                              // \\?\C:\work
here.canonicalize()?.starts_with(&here);           // false
Path::new("not/yet").canonicalize();               // Err(NotFound)
std::path::absolute("not/yet")?;                   // C:\work\not\yet
```

Run on Rust 1.96 on Windows.

* **To make a path absolute, use `std::path::absolute`** (Rust 1.79). It does not touch the disk, keeps links,
  and works before the file exists. On Unix it keeps `..` as it is.
* **Canonicalize to answer one question: is this the same file?** Do it to both sides, at the moment of the
  comparison, and throw the result away.
* **Keep the path as the user wrote it** for messages, for a configuration file, and for the programs you
  start. Many tools cannot use the `\\?\` form. The `dunce` crate removes it where that is safe.
* **A link is often there on purpose.** A program that looks at the name or the folder it was started from
  finds another one after the link is followed.
* **A check against a root folder needs the canonical form of both**, or a link leads out of it. The file can
  also change between the check and the use.
* **Forbid `Path::canonicalize` and `fs::canonicalize`** in `clippy.toml`, and allow it in the one function that
  compares.
* **Test with a link to the folder**, and on Windows.

Failure-mode check, for each `canonicalize`: **is the result compared with another canonical path and then
dropped, or does it go somewhere?**

The test side of this is `[R:xplat-fixtures]`.

## End quietly when the reader of your output has gone [R:a-closed-pipe-is-a-normal-end]

> Partly held by lint:clippy::print_stdout + pack-test:held::output::run_tool where the controls pack is installed; a `writeln!` whose BrokenPipe is reported as a failure is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits clap 329fe4a2; helix 8702aaae; ruff 96e7f3f96, 90dc7438e; just d900192; bat a9b112b; fd 2ea23c0; hyperfine c0b3834; vector f2f39c0f9; deno da3c9ec69; rustup a91bc758 -- read 2026-12-23.

`println!` panics when the write fails. Rust programs ignore SIGPIPE, so a closed pipe does not end them as it
ends a C program. They see the error.

```rust
fn run() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for row in rows() { writeln!(out, "{row}")?; }
    out.flush()                                              // an error at the end is an error too
}
fn main() -> io::Result<()> {
    match run() {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}
```

With `| head -1` on Rust 1.96, a loop of `println!` panicked with `failed printing to stdout` and exit code
101. The program above printed one row and exited with 0.

* **Write results to a locked, buffered writer, and return its errors.** `println!` takes the lock and
  flushes on every line.
* **Handle `BrokenPipe` in one place, in `main`.** Other write errors, such as a full disk, still fail.
* **Call `flush` yourself.** When a `BufWriter` is dropped, it ignores the error.
* **Check the side paths**: `--help`, a list of themes, a second command, a progress bar. bat and ruff each
  had to fix one of those in a commit of its own.
* **Turn on `clippy::print_stdout`** in a command line tool, so that a new `println!` is a decision.
* **Test it**: start the program, read one line, close the pipe, and check the exit code.

Failure-mode check: **what does this program print, and what does it exit with, under `| head -1`?**

## A comparator gives one consistent order, or the sort may panic [R:a-comparator-is-a-total-order]

> Partly held by lint:clippy::disallowed_methods[std::cmp::PartialOrd::partial_cmp] + lint:clippy::derive_ord_xor_partial_ord + pack-property:held::testing::is_an_order where the controls pack is installed; a hand-written `Ord` or closure that contradicts itself and has no property test is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits hickory-dns dbbd8be3; vector 582fd3cfd; nushell 12f7273ab -- read 2026-12-23.

Since Rust 1.81 the standard sort may panic when the comparison contradicts itself. More often it says
nothing and returns a list that is not sorted.

```rust
v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal)); // NaN "equals" everything: no order
v.sort_by(f64::total_cmp);                                     // one order, NaN included
let mut keyed: Vec<_> = v.into_iter().map(|s| (s.score_now(), s)).collect();   // each key computed once
keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
```

* **Do not sort by `to_bits()`.** It put -1.0 and -5.0 after 3.0.
* **Sort floats with `total_cmp`**, or refuse NaN when the value comes in and wrap it in a type that
  implements `Ord`.
* **Never read a clock, a counter or a lock inside a comparison.** hickory computed a decaying score there,
  and one server had two scores in one sort. Compute the keys first.
* **Derive `Ord`.** If you write it, compare the same fields in the same sequence on every path, with
  `a.x.cmp(&b.x).then_with(|| ...)`.
* **Let `PartialOrd` call `Ord`, and keep `Eq` in agreement.** A `BTreeMap` or a `BinaryHeap` with a
  contradictory order loses items without a panic.
* **Different kinds of value need a rank first.** nushell compared two records by their common columns, and
  three records could go round in a circle.
* **Test it with `proptest`**: for any three values, `a <= b` and `b <= c` must give `a <= c`.

Failure-mode check: **are there three values for which this says a < b, b < c and c < a, or "equal" twice
and "less" once?**

Rust and not only Rust: Java's sort throws "Comparison method violates its general contract!" for the same
reason. The type that keeps NaN out is `[R:parse-dont-validate]`.

## Keep a path, an argument and a variable from the system as OsStr [R:a-path-is-not-a-string]

> Partly held by lint:clippy::disallowed_methods[R:a-path-is-not-a-string] + pack-detector:ast-grep[display-as-a-path] where the controls pack is installed; a path put into a longer `format!` is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits fd 6c9e743; uv f385b7aa2; cargo 87fdf7660; rustup 7fac19df, ae1ca03c; qdrant 1abe3927e; helix 23907a06; nushell 3fa2e1679; vector 2485565b3; starship 5ee09aa4 -- read 2026-12-23.

The system promises bytes on Unix and 16-bit units on Windows. It does not promise text.

```rust
for (key, value) in std::env::vars() { }       // panics if ANY variable is not Unicode
for (key, value) in std::env::vars_os() { }    // gives them all

cmd.arg(path);                                 // takes any AsRef<OsStr>: no conversion
cmd.arg(path.to_str().unwrap());               // panics for one user in ten thousand
```

Run on Rust 1.96 on Windows. Two different names that are not Unicode became the same text under
`to_string_lossy`. A path built from it opens another file, or none.

* **Take `&Path`, and pass `&Path` on.** `Command::arg`, `fs` and a `PathBuf` argument in `clap` need no
  `String`.
* **Use `args_os`, `vars_os` and `var_os`.** `env::args()` panics on such an argument as well.
* **Use `path.display()` only for people.** Never parse it, hash it, or use it as a key.
* **Where text is really needed, such as JSON, return an error that names the path** with `{path:?}`, or use an
  encoding that can be reversed.
* **For output that another program reads, write the bytes**, with a zero byte between names.
* **Skip the bad entry and not the whole list.** nushell first dropped all of `PATH` for one bad folder, and
  then could not find `cmd.exe`.
* **Forbid the short forms** in `clippy.toml` with `disallowed-methods`: `Path::to_str`,
  `Path::to_string_lossy`, `env::args`, `env::vars`.
* **Test with one bad name**: `OsStr::from_bytes(b"a\xff")` on Unix, `OsString::from_wide(&[0x61, 0xD800])` on
  Windows.

Failure-mode check, for each path that becomes text: **who reads it, a person or a program?**

## End a RefCell borrow before you call anything that can come back [R:a-refcell-borrow-ends-before-other-code-runs]

> Partly held by lint:clippy::disallowed_types[std::cell::RefCell] where the controls pack is installed; a `RefCell` that a dependency hands out is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits zed 78f5d7446, a658e1d3b; bevy cc4398e17; deno 20a89d46c; actix-web f6ff056b; wezterm 900bab10; cargo 3f2ece7a9, 628ae1d7e; meilisearch 0a21d9bfb -- read 2026-12-23.

```rust
for f in cell.borrow().iter() { f(&cell); }          // f calls cell.borrow_mut(): panic

let handlers = cell.borrow().clone();                 // copied out, and the borrow has ended
for f in &handlers { f(&cell); }
```

The hidden form is a temporary. On Rust 1.96 this panicked, because the borrow in the head of a `match` lives
to the end of the last arm:

```rust
match cell.borrow_mut().take() { Some(_) => { cell.borrow_mut().replace(2); } None => {} }

let taken = cell.borrow_mut().take();                 // the borrow ends at this semicolon
if taken.is_some() { cell.borrow_mut().replace(2); }
```

* **Take the value out, end the borrow, then act.** `take()`, `replace()` and a clone of an `Rc` are short.
* **Use a `Cell` for small `Copy` values.** It never lends anything, so it cannot panic.
* **Count the operating system as a caller.** Showing a window or moving the focus can run your handler
  before the call returns.
* **Hide the cell in a type whose methods return values**, never a `Ref`, and never run a caller's closure.
* **`clippy::await_holding_refcell_ref` is on by default** and finds the `.await` case only.
  `clippy::significant_drop_in_scrutinee` reports the `match` form for a `Mutex` and not for a `RefCell`, and
  `clippy::single_match` offers an `if let` that panics as well. To cover the rest, ban
  `std::cell::RefCell` under `disallowed-types` in `clippy.toml`, and allow it in the one type that hides it.
* **`try_borrow_mut` does not repair this.** It turns the panic into a lost update, unless you put the work in
  a queue.

Failure-mode check, for each `borrow`: **which code that I did not write runs before it ends?**

With threads the same shape is a deadlock and not a panic: `[R:a-lock-is-hidden-behind-sync-methods]`.

## Cut a string where a character ends, never at a byte you counted [R:a-string-is-cut-at-a-char-boundary]

> Partly held by lint:clippy::string_slice + lint:clippy::disallowed_methods[R:a-string-is-cut-at-a-char-boundary] where the controls pack is installed; a cut between characters that a reader sees as one is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nushell 4c8bc5868, d52c66f0a; influxdb 92133efbc; cargo 016f414a5; qdrant e941be438, ce468c04f; vector ef57b2316; uv 4861b285b; polars 8b8dc1e82 -- and in Go alertmanager f0f37b91 -- read 2026-12-23.

A `&str` is indexed in bytes, and `&s[..n]` panics when `n` is inside a character. English test data
never finds it.

```rust
let short = &line[..80];                      // panics on some input

fn truncate(s: &str, max: usize) -> &str {    // at most max bytes, always whole characters
    let mut end = max.min(s.len());
    while !s.is_char_boundary(end) { end -= 1; }
    &s[..end]
}
```

* **For a prefix, a suffix or a separator, use the methods that return strings**: `strip_prefix`,
  `split_once`, `split_at_checked`. They leave no position to get wrong.
* **Use `s.get(a..b)` where the position comes from elsewhere.** It gives `None` instead of a panic.
* **Say in the name which unit you hold**: `byte_pos`, `char_pos`, `column`. nushell kept a cursor in
  characters and passed it to `String::insert`, which takes bytes. A newtype makes that an error.
* **Move a cursor by `c.len_utf8()`**, never by one.
* **Do not compare `len()` with a limit and then cut by `chars()`.** One counts bytes, the other does not.
* **What a reader sees as one character can be several.** To cut for display, use grapheme clusters.
* **Work on `&[u8]`** when the data is bytes that look like text, such as a log line of unknown encoding.
* **Test each cut with `"é"`, a flag emoji and the empty string.**

Failure-mode check, for each index into a string: **who computed this number, and in which unit?**

In JavaScript the same mistake gives a broken character and no error:
`[R:a-string-is-counted-in-code-units]`.

## Return an ExitCode from main: process::exit runs no destructor [R:an-exit-runs-no-destructor]

> Written down from Commits tikv 074310981; delta 35ba0dc; sccache f40e872 -- read 2026-12-23.

```rust
let mut w = BufWriter::new(File::create("out.txt")?);
w.write_all(b"hello")?;
std::process::exit(3);              // out.txt has 0 bytes

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); ExitCode::from(2) }
    }
}
```

The empty file was made on Rust 1.96.

* **Return from `main`.** By then everything in `run` has been dropped. `ExitCode::from(2)` carries any status
  up to 255.
* **Give the exit code a type**: an enum with one variant for each status, which `main` converts. Functions
  return it or an error, and none of them ends the process.
* **Look for exits in libraries.** clap's `parse()` and `Error::exit()` end the process. Call `try_parse()`,
  print the error, and return its `exit_code()`. sccache lost a profile through `--version`.
* **With tokio, a blocked thread holds up the return.** After a read of `tokio::io::stdin()` was given up,
  `main` returned only when the input closed, 4 s later. Drop your own values, then call
  `Runtime::shutdown_background`.
* **If an early exit cannot be avoided, flush first**: standard output, the log writer, and any guard of
  `tracing_appender`.
* **Forbid it with `clippy::exit`**, which is off by default. It allows the call in `main` itself.
* **A destructor is not a promise in any case.** A killed process runs none, so what must be on the disk is
  flushed and synced where it is written.

Failure-mode check, for each `exit`: **what is alive in the callers, and what does its `Drop` do?**

The Go form is `[R:a-fatal-log-runs-no-defer]`. With `panic = "abort"`, a panic skips every `Drop` too.

## Collect into a Result: flat_map, flatten, filter_map with ok and while let Ok all throw the errors away [R:an-iterator-drops-the-errors-it-is-told-to-skip]

> Written down from Commits zebra f2ec7e5; datafusion b09205af; nushell f9c465236; qdrant d73f359db; deno 49a1c401e -- read 2026-12-23.

A `Result` is also an iterator, with one item for `Ok` and none for `Err`. So a `flat_map` over a function
that can fail compiles, and skips what failed.

```rust
let v = ["1", "x", "3"];
v.iter().flat_map(|s| s.parse::<i64>()).sum::<i64>();              // 4
v.iter().map(|s| s.parse::<i64>()).sum::<Result<i64, _>>();        // Err(invalid digit)
v.iter().map(|s| s.parse::<i64>()).collect::<Result<Vec<_>, _>>(); // Err(invalid digit)
```

Run on Rust 1.96. In zebra the function itself returned a `Result`, and the
failed item did not reach it.

* **Use `map`, and collect or sum into a `Result`.** It stops at the first error. `try_fold` does the same
  with a state.
* **Read with `read_to_end`, `io::copy` or `match`.** `while let Ok(n) = r.read(..)` takes an error
  for the end: in a trial it returned 2 bytes and no error. At the real end `read` gives `Ok(0)`, so without a
  `break` on zero the loop never ends (`[R:a-count-of-zero-ends-the-loop]`).
* **If one bad item may be skipped, say so in the code**: a `match` that counts it and writes a log line with
  its name. Return the count with the result.
* **Search for `.ok()?`, `.flatten()`, `filter_map(Result::ok)` and `if let Ok`** without an `else`. Ask of
  each what the user sees when it is an `Err`. deno left files with unusual names out of its listing.
* **Do not count on Clippy.** It was silent for the `flat_map` and the `filter_map` here.
  `lines_filter_map_ok` proposes `map_while(Result::ok)`, which ends the loop and still hides the error.
* **Test with a bad item in the middle**, and assert that the caller gets the error.

Failure-mode check: **if the third item fails, how does the caller learn that there is one item less?**

A receiver in `while let Ok` is `[R:a-lagging-receiver-is-not-a-closed-one]`.

## Subtract unsigned numbers with a method that says what happens below zero [R:an-unsigned-subtraction-checks-first]

> Partly held by lint:clippy::arithmetic_side_effects + lint:clippy::unchecked_time_subtraction + lint:clippy::disallowed_methods[std::ops::Sub::sub,std::ops::SubAssign::sub_assign] where the controls pack is installed; a `saturating_sub` that hides a wrong count is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits diesel 3b235e08; helix 28780c87, 10f07d7e; bat 26899e3; axum 816407a; quinn b699e5c8, ec7987f8; tokio ebf61b45; sqlx 5d3787ef; zed e052127e1; nushell 31a60c7cd; h2 0189722; polars 219ba8ff7; vector bd9b87700; nextest 5721906b; rust-libp2p a753ab0a -- read 2026-12-23.

```rust
let left = width - used;                   // debug: panic; release: 18446744073709551612
let left = width.saturating_sub(used);     // nothing left is a normal case
let start = len.checked_sub(suffix).ok_or(Error::Range { len, suffix })?;   // it is an error
```

The first line was run on Rust 1.96 with 1 and 5. The debug build stopped with `attempt to subtract with
overflow`, and the release build printed the number above.

* **Choose by meaning.** `saturating_sub` where zero is the right answer, `checked_sub` where it is an error,
  `abs_diff` for a distance.
* **Look first at the empty case**: `len - 1`, `rows - 1`, `index - 1` on the first line. Use `last()`,
  `split_last()` or `checked_sub(1)`.
* **Do not hide a wrong count.** If a counter must never go below zero, `saturating_sub` covers the bug. Find
  the second decrement, or the one that came too early.
* **`Instant - Duration` panics**, in release as well. Use `checked_sub`.
* **Set `overflow-checks = true` under `[profile.release]`** unless a measurement says no. A panic with a line
  number is better than a wrong number.
* **Turn on `clippy::arithmetic_side_effects` and `clippy::unchecked_time_subtraction`.** Both are off by
  default. The first reports bare `-` and `+` everywhere, so begin with the crates that read outside data.
* **Give a width or a balance its own type** without `Sub`, and one method, `left_after`. A bare `-` then does
  not compile (E0369).

Failure-mode check, for each minus: **what if the right side is larger by one?**

The other end, where a signed number has no positive form, is `[R:the-lowest-integer-has-no-positive]`.
For input from outside, see `[R:bytes-from-outside-never-reach-a-panic]`. Go wraps with no panic in any build:
`[R:an-integer-conversion-wraps-silently]`.

## Take the size of a signed number with unsigned_abs or checked_abs, because the lowest one has no positive form [R:the-lowest-integer-has-no-positive]

> Written down from Commits typst 2df6f94; jiff a8bbd6c; time afceadc; influxdb 6f07b3f54; pgx 25eeda2; go af824cc606 -- read 2026-12-23.

`i64` goes from -9223372036854775808 to 9223372036854775807. The first has no partner.

| `i64::MIN` | debug | release |
|---|---|---|
| `.abs()` | panic | -9223372036854775808 |
| `-m` | panic | -9223372036854775808 |
| `m / -1` | panic | panic |

```rust
let size: u64 = m.unsigned_abs();                    // 9223372036854775808, always right
let m = m.checked_abs().ok_or(Error::TooLarge)?;     // it stays signed, and may not fit
```

Run on Rust 1.96 with the default profiles.

* **Use `unsigned_abs` when only the size matters**: a distance, a number to print, a sum.
* **Use `checked_abs`, `checked_neg`, `checked_div` and `checked_rem`** when the value stays signed and comes
  from outside.
* **Division by -1 is the second way to fail**, after division by zero. Test for both, or use `checked_div`.
* **Do not rely on the panic.** It is there only with `overflow-checks`, which release builds leave off. jiff's
  documentation promised a panic that came only in debug builds.
* **Format a number by its size and its sign apart.** pgx printed `--2562047788`.
* **Put `MIN`, `-1`, `0` and `MAX` in every test of a function on signed integers.** Name them also in a
  property test: a random `i64` is almost never `MIN`.

Failure-mode check: **what does this give for `i64::MIN`, in the release build?**

In Go `-m`, `m / -1` and a hand-written `abs` give back the negative number and never panic. The other end of
the range is `[R:an-unsigned-subtraction-checks-first]`.

## Add an extension with with_added_extension or format!, because with_extension replaces what follows the last dot [R:with-extension-cuts-at-the-last-dot]

> Written down from Commits pixi c3aec7e; deno 366b2f1ed; tauri b52da29; rust f7c51a2d2f -- read 2026-12-23.

```rust
Path::new("my-app-2.9.2").with_extension("so");          // my-app-2.9.so
Path::new("my-app-2.9.2").with_added_extension("so");    // my-app-2.9.2.so
dir.join(format!("{name}.so"));                          // my-app-2.9.2.so
```

Run on Rust 1.96. `foo-1.2.1` and `foo-1.2.2` both become `foo-1.2.json`, so one cache entry overwrites the
other.

* **Use `with_extension` only to exchange an extension** that you know is there, such as `.rs` for `.d`.
* **To add one, use `with_added_extension`** (Rust 1.91),
  or build the name with `format!` before it becomes a path.
* **Expect dots in names that people or packages choose**: versions, domains, `my.package`, hashes with a
  suffix.
* **The same holds for `file_stem` and `extension`.** The stem of `a.tar.gz` is `a.tar`, and the "extension" of
  `my-app-2.9.2` is `2`.
* **Put a name with a version in the test**, and test that two versions give two paths.

Failure-mode check: **what does this return for the name `app-1.2`?**

Go's `filepath.Ext` cuts at the last dot too.

## Repeat a check after you get the lock, and compare the thing itself, not only its name [R:a-check-before-the-lock-is-made-again-inside]

> Partly held by type:house_types::OnceMap + lint:clippy::disallowed_types[std::sync::Mutex] where the controls pack is installed; whether a check in one lock call and the act in the next, or state outside the process, can race is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nvm 739a1f2; zfs a2dee0d84; h2 be12983; kafka 23d53d245f; caddy 99687582; trpc 65cfaadc -- in shell, C, Rust, Java, Go and TypeScript -- read 2026-12-23.

Waiting for a lock is time in which others work. What was true before the wait is a guess after it.

```text
if installed(v): return
lock
if installed(v): unlock, return      the one we waited for may have done it
install(v)
```

* **Check again as the first act inside the lock.** The check outside is only a shortcut, and it may be
  removed without harm.
* **Compare identity, not only the key.** A client left, came back under the same name, and Kafka then
  removed its new session. Keep the object, a generation number or a connection id, and remove only if
  it still matches.
* **Read sizes and limits under the lock that protects them.** ZFS read the file size first, waited, and
  wrote past the new end.
* **After any wait, ask whether you are still wanted.** trpc fetched new parameters for a subscription
  that had been cancelled, and opened a connection that nothing closed.
* **Where the state is outside the process**, put the check into the write: a condition in the `UPDATE`,
  `mkdir` for a lock folder, an "if unchanged" header.

Failure-mode check, for each decision: **could someone have changed this between the line that read it and
the line that uses it?**

`[R:state-read-before-an-await-is-stale-after-it]` (JavaScript) and `[R:a-read-then-write-is-one-transaction]`
(SQL) are the same mistake where there is no lock.

## Sync a file before you rename it, and sync its directory before you rely on the new name [R:a-file-is-on-disk-before-its-name-points-to-it]

> Partly held by type:house_types::Staged + lint:clippy::disallowed_methods[std::fs::rename] where the controls pack is installed; whether a rename by a script or an unlisted crate syncs the file first is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits etcd cf31e1f60, 780ec6178; pebble 79b311b8, 15b500fb, d9a912e8; prometheus 5ea6bdca1, e46ec89de; neon f3e4f85e, cde1654d; tantivy c3cc9340; raft-engine 29a4e7c -- read 2026-12-23.

A rename is atomic for a program that reads the folder. It says nothing about what is on the disk
after a power cut. Syncing a file does not sync the folder entry that names it.

```text
write  data.tmp
sync   data.tmp                 the content is on the disk
rename data.tmp -> data
sync   the folder               the name is on the disk
write and sync the marker       only now may anything say "use data"
```

* **Sync the file before the rename**, and stop if the sync fails. A failed sync can drop the data, so
  a second try that succeeds proves nothing. neon ends the process instead.
* **Sync the folder after the rename**, not the file again. neon had synced the wrong one.
  Windows refuses the call: Go says `Access is denied`. Skip it there, and only there.
* **Sync before you write whatever refers to it**: a marker, a manifest, a log record. Pebble created
  a file and its marker, then synced the folder once, and a crash could keep only the marker.
* **Do the same when the file already exists.** A retry that finds it does not know that the earlier
  attempt reached its last sync.
* **Use a library that names this**, and read what its `sync` or `flush` does. A flush often reaches
  only the operating system. One engine's own `sync()` did not sync the active log.
* **Skip it on purpose for what can be made again**: a cache, a build output. Each sync costs
  milliseconds. Say so in a comment.

Failure-mode check: **if the power went now, which names on the disk would point to something that is
not there?**

The temporary file has to be on the same file system: `[R:a-rename-stays-on-one-file-system]`.
The shell form, for readers and not for power cuts, is `[R:a-redirect-empties-its-target-first]`.
`[R:a-state-is-recorded-before-it-is-announced]` is the same order in memory.

## Make the temporary file in the folder where it will end, because a rename cannot cross file systems [R:a-rename-stays-on-one-file-system]

> Written down from Commits zed 6bd235c1a; pocketbase 7a3223e; tauri fd125f7; ollama 88738b3 -- read 2026-12-23.

```text
wrong:  tmp = new file in /tmp;            write tmp;  rename(tmp, /data/config.json)
right:  tmp = new file in /data;           write tmp;  rename(tmp, /data/config.json)
```

On Linux the first form gave `rename /tmp/x.part /dev/shm/x: invalid cross-device link`. It works on the machine
of the author, where both are one disk.

* **Make the temporary file beside its target**: `os.CreateTemp(filepath.Dir(target), ...)` in Go,
  `NamedTempFile::new_in(dir)` in Rust. It also has room there if the target has.
* **For a whole folder, keep a `staging` folder inside the data folder.** zed and pocketbase did that. Leave it
  out of backups and listings.
* **A fallback that copies is not a rename.** A reader can see half of the file. Copy to a temporary name beside
  the target, sync it, and rename that.
* **Two mounts count as two, also of one disk.** Between two bind mounts with the same device number the rename
  gave `EXDEV`. So do not compare `st_dev`: try the rename.
* **A file that is itself a mount cannot be replaced.** A bind-mounted file, as containers use for
  settings, gave `EBUSY`. Mount its folder.
* **Set the mode before the rename.** `os.CreateTemp` makes the file 0600, and the target gets that.
* **Do not hide the error.** `EXDEV`, or `ErrorKind::CrossesDevices`, says what is wrong. "File not found" sends
  people the wrong way.
* **Remove what an interrupted run left behind**, at the start, by its name pattern.
* **Test with a target on another file system.** In a Linux container, `/dev/shm` is one.

Failure-mode check: **are these two paths on one file system on every machine, also with a mounted volume?**

What must be synced before and after the rename is `[R:a-file-is-on-disk-before-its-name-points-to-it]`.

## Finish the record before the step that lets anyone else act on it [R:a-state-is-recorded-before-it-is-announced]

> Partly held by type:house_types::Pool where the controls pack is installed; whether a wake, cancel or send outside the pool comes after its state is recorded is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits sqlx 5d3787ef; vector 655e4a936; grpc-go e4711283; celery 0a21142a; zfs acd414732; guava ebffd0d52 -- read 2026-12-23.

The other side can run between any two of your lines. Once it can see the item, it may use it, finish
with it and update the same state, all before your next line.

```text
wrong:  push the connection to the pool    another task takes it: count 0 - 1 wraps around
        count += 1

right:  count += 1                         for a moment the count is one too high: harmless
        push the connection to the pool
```

* **Put the announcing step last**: the send, the wake, the cancel, the push, the close, the rename.
* **Pick the order whose half-way state is harmless.** One too many makes a reader look and find
  nothing. One too few makes it wrap, or skip real work.
* **Set the final state before you cancel.** In grpc-go, whoever woke from the cancellation could
  still see a running stream.
* **Build it completely before you publish it.** Celery made a session visible before its statements were
  prepared, and ZFS a list before its first entry was in it. Use a local variable, and assign last.
* **On the way out, reverse it**: take the item back first, then lower the count.
* **Or do both steps under one lock**, so that nobody can see the middle.
* **Test it by putting a pause between the two lines.** If the pause breaks the program, the order is
  wrong.

Failure-mode check, for each send, wake or cancel: **if the other side ran to its end before my next
line, what would it find wrong?**

`[R:transient-state-is-not-a-terminal-state]` is the reader's half, for a queue without locks.
`[R:a-dropped-future-stops-at-its-await]` needs the same order for a different reason.

## Change the condition under the lock before you wake, because a wakeup that finds nobody asleep is lost [R:a-wakeup-finds-only-those-who-sleep]

> Written down from Commits lnd a1dd51ef; dolt 56bafb93; juicefs e7b31f3; databend e76a65e5 -- read 2026-12-23.

```text
waiter                          waker
lock; is it done? no
                                done = true; signal      nobody is asleep: the signal is gone
wait (sleeps for ever)
```

With the waker's two steps under the lock, they cannot come between the waiter's two.

```go
stop := context.AfterFunc(ctx, func() {
	g.mu.Lock()                      // without this line and the next, the waiter slept on after the cancel
	defer g.mu.Unlock()
	g.cond.Broadcast()
})
defer stop()

g.mu.Lock()
defer g.mu.Unlock()
for !g.open {
	if err := ctx.Err(); err != nil { return err }
	g.cond.Wait()
}
```

Run on Go 1.27 with 50 ms of sleep between the test and `Wait`: without the lock it was still asleep after 2 s.

* **Everything that the waiter tests is changed under the waiter's lock**, the stop flag and the cancellation
  too.
* **Wait in a loop that tests again.** A wakeup says "look", and not "it is done".
* **`notify_one` or `notify_all`: count who may be asleep.** One signal for two kinds of waiter can wake the
  wrong one. When in doubt, wake all.
* **Know what your tool remembers.** In tokio, `notify_one` stores one permit and `notify_waiters` stores none.
  Two calls of `notify_one` before anyone waits also wake only one. With `notify_waiters`, make the `notified()`
  future first, then test the state, then await it.
* **A send with a `default` on an unbuffered channel is a signal that can be lost.** juicefs built a condition
  variable on that. Use a buffer of one, and test the state after each receive.
* **Prefer a tool that keeps the state**: a closed channel, a `watch` channel, a semaphore, a
  `CancellationToken`. One who comes late still sees it.
* **Test by putting a sleep between the test and the wait.** Then the rare hang comes every time.

Failure-mode check: **if the signal came just before the waiter went to sleep, what would wake it?**

The worker that ends without any signal is `[R:a-worker-that-stops-tells-its-waiters]`. A poll function that
does not keep its waker is `[R:a-poll-keeps-the-latest-waker]`.

## Every way out of a worker answers those who wait for it [R:a-worker-that-stops-tells-its-waiters]

> Partly held by type:house_types::Reply where the controls pack is installed; whether a worker that hangs, or a promise made without Reply, tells its waiters is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits neon 72b3c9cd, 517a3d0d; consul 0ac8ae6c3; moby f138a5bba9; h2 30998f2; celery 992e9b5d; netty 1cc6a79d4, 3e8052465; undici 9ceae23f; trpc 89c7140c -- in Rust, Go, Python, Java and JavaScript -- read 2026-12-23.

The normal path answers. The hang is on another path: an early return, a shutdown, a cancel, an error
inside the code that reports errors. Nothing crashes and nothing is logged.

```text
wrong:  loop { job = take(); if shutting_down { return }; job.reply(run(job)) }
right:  loop { job = take(); if shutting_down { job.reply(Stopped); break }; ... }
        for each job still in the queue: job.reply(Stopped)
```

* **List the exits, and name for each the line that answers.** Include a panic or exception, a cancel,
  a full queue, and an answer that could not be decoded.
* **Put the answer in what always runs**: `finally`, `defer`, a guard's `Drop`. Then a new early return
  cannot skip it.
* **Answer those who are still in the queue** when the worker ends, and refuse those who come later.
* **Tell every kind of waiter.** h2 woke the receiving task after a reset, and not the sending one.
* **Give the answer that is final.** Celery stored "will retry" for a task that nothing would run again,
  so callers waited.
* **Check the error path's own errors.** Netty passed an empty cause to its "failed" call. That threw,
  and the handshake never ended.
* **Give the waiter a limit as well.** It is the second line of defence, and it is what makes the
  missing answer visible.

Failure-mode check, for each `return` in this worker: **who is waiting now, and which line tells them?**

The waiter's half is `[R:every-outside-wait-has-a-deadline]` in tokio and
`[R:every-goroutine-has-a-way-to-stop]` in Go.

## Copy an object you were given before you change it, down to the part you change [R:an-argument-is-read-not-edited]

> Partly held by type:Deep + lint:eslint:no-param-reassign where the controls pack is installed; whether a list method, a second name or Object.assign edits the argument, or a reference to it is kept is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits moby 9ebbf652bd; go 350118666d; go-redis 46ddf76; quic-go 5626d56b; fastify 5c081d4b; deno 3c5584106; vite b4bf59686; typeorm b8dbca51; socket.io a3961e05; urllib3 8afb98b; polars 3f58c8fc9; celery 028df35e -- read 2026-12-23.

The first call works. The second one, with the same options object, gets what the first one left in it.

```js
header(name, value) { this.h[name] = value }            // keeps the caller's array
// later: this.h['set-cookie'].push(cookie)             // and grows it, on every request

header(name, value) { this.h[name] = Array.isArray(value) ? [...value] : value }
```

Three requests that shared one default array of one cookie left four cookies in it.

* **Put a default in a local variable**, not back into the options you were given.
* **Copy what you will change, and the level you change it at.** `{...opts}`, `dict.copy()`, `*cfg` in Go
  and `tls.Config.Clone()` are one level deep: the slice or the header map inside is still the caller's.
  Go's own `net/http` had that bug.
* **Copy what you keep.** If you read the object again later, on a reply or a retry, the caller may have
  changed it in between.
* **Sharing is normal**: a module-level default, one client for ten workers. A write then is a data race.
* **Where a function must change its argument, say so in the name**, and return nothing.
* **In Rust, take `&T` or an owned `T`** and the compiler holds this. An `Arc<Mutex<T>>` gives it away.
* **Test it**: call twice with one frozen or deeply compared object. `Object.freeze` is one level deep too.

Failure-mode check: **if the caller passes this same object again, or from two threads, what is different
the second time?**

Python's shared default value is `[R:a-default-argument-is-evaluated-once]`. How deep a copy goes is
`[R:a-copy-is-one-level-deep]`. The same from the owner's side, in Java, is
`[R:no-reference-to-internals-escapes]`.

## Under a lock, run only code that you can see to its end [R:only-your-own-code-runs-under-a-lock]

> Partly held by type:house_types::EventLock + lint:clippy::disallowed_types[std::sync::Mutex] where the controls pack is installed; whether a blocking send, or the drop of a foreign value, runs inside the closure is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits h2 ab6f148; celery 30838641, 30402bd0; minio 22aa16ab, 3415c4dd; consul 1b3b4fc65; kafka 1808171138; spring-framework 66cce0bb3b, 50a26dbe97 -- in Rust, Python, Go and Java -- read 2026-12-23.

A lock is safe to hold while you can name every line that runs until it is released. A call that leaves
your code can come back for the same lock, or wait for someone who needs it.

```text
wrong:  lock; for each listener: listener(event); unlock
right:  lock; to_call = copy of listeners; unlock; for each: listener(event)
```

* **Take what you need, unlock, then call.** This holds for listeners, factories, loaders, and
  "compute if absent" functions of a concurrent map.
* **Do not send or receive under a lock.** A queue is only free until it is full. In minio the sender
  held the lock that the closing side needed.
* **A destructor or finaliser is a call.** Dropping a user's value ran code that wanted h2's lock.
  Python's garbage collector can run `__del__` at any allocation, also inside your own locked section.
* **Give locks one order, and write it down.** Kafka's repair was one sentence: the store lock first,
  then the position lock. Two orders in two places deadlock only when both run together.
* **After you lock again, check again**: `[R:a-check-before-the-lock-is-made-again-inside]`.
* **Test it** with a callback that calls back, and with a queue of size one.

Failure-mode check, for each call between lock and unlock: **can I open its source and see that it takes
no lock and waits for nothing?**

Local forms: `[R:shared-state-is-locked-or-owned]` (Go), `[R:a-lock-is-hidden-behind-sync-methods]`
(tokio), `[R:never-block-on-a-rust-lock-while-attached]` (pyo3).

## A command inside `while read` shares its standard input and can swallow the rest of the list [R:a-command-in-a-loop-eats-its-input]

> Written down from ShellCheck SC2095; bash(1) 5.2, REDIRECTION -- read, and the examples run on bash 5.2.21, 2026-12-21.

The loop and every command in its body read the same descriptor. The first one that reads it wins.

* **Close it for the command**: `ssh -n host cmd`, `ffmpeg -nostdin`, or `cmd </dev/null` for
  anything else.
* **Or give the list a descriptor of its own**, which protects against every command in the body,
  including the one added next year:

```bash
while read -r -u 3 host; do
    ssh "$host" uptime
done 3< hosts.txt
```

* **Count.** Print how many items were processed and compare with how many there were. The symptom is
  "only the first host was updated", and the exit status is 0.
* **ShellCheck knows only a few commands by name.** A function or a script of yours that calls `ssh`
  is not flagged.
* **`read` needs `-r`**, or it eats backslashes, and `IFS=` in front when leading spaces matter. A last
  line with no newline is skipped unless the loop is `while read -r x || [ -n "$x" ]`.

Failure-mode check: **does anything in this body, or anything it calls, read standard input?**

## `local x=$(cmd)` succeeds whatever `cmd` did: declare first, then assign [R:a-declaration-hides-its-commands-exit]

> Written down from ShellCheck SC2155 and SC2312 (optional check); bash(1) 5.2, SIMPLE COMMAND EXPANSION -- read, and the examples run on bash 5.2.21, 2026-12-21.

A plain assignment carries the status of its command substitution. Add `local` in front and the
status is that of `local`.

```bash
local dir=$(mktemp -d)       # mktemp fails, dir is empty, the script goes on
rm -rf "$dir/"*              # and this is now the root directory

local dir
dir=$(mktemp -d) || return   # the failure is seen
```

* **Two statements, always**, for `local`, `export`, `readonly`, `declare` and `typeset`. A constant
  (`local n=0`) is fine on one line.
* **Never put a command that can fail inside another command's arguments.** `echo "at $(git rev-parse
  HEAD)"` prints an empty string and exits 0. Assign it, check it, then print it.
* **An empty result is not an error either.** If the value must exist, say so on use with
  `"${dir:?}"` (`[R:a-destructive-path-is-proved-non-empty]`).

ShellCheck holds the first by default. The second needs `enable=check-extra-masked-returns`.

Failure-mode check: **if this command printed nothing and failed, what would the variable hold?**

## Before `rm -rf` under a variable, prove the variable is not empty [R:a-destructive-path-is-proved-non-empty]

> Written down from ShellCheck SC2115; bash(1) 5.2, Parameter Expansion -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **`"${dir:?}"` on the line that deletes.** It stops the script when the variable is unset **or**
  empty. `set -u` only sees unset, and a failed `$(...)` gives you empty
  (`[R:a-declaration-hides-its-commands-exit]`).

```bash
rm -rf "$dir/"*              # empty dir: everything under /
rm -rf -- "${dir:?}/"*       # empty dir: the script stops
```

* **Delete only what you made.** Create it with `mktemp -d`, keep that one variable, and remove it in
  the exit trap (`[R:cleanup-lives-in-an-exit-trap]`). Do not rebuild the path from its parts.
* **For a path that came from outside**, check that it is where you expect: resolve it with
  `realpath` and compare the prefix, slash included, before touching it.
* **Print the target first** when a person is running it, and offer a dry run.

Failure-mode check: **what is the largest thing this line deletes if one variable is empty?**

## A `cd` that fails leaves the script in the old folder: check it on the same line [R:a-failed-cd-stops-the-script]

> Written down from ShellCheck SC2164 -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **`cd "$dir" || exit`** in a script, `|| return` in a function. Do it under `set -e` too: a caller
  can have switched that off (`[R:errexit-is-off-inside-a-condition]`), and ShellCheck stops reporting
  an unchecked `cd` as soon as the file says `set -e`.
* **Do it in a subshell when the change is temporary**, so there is no way back to get wrong:

```bash
( cd "$dir" && make )       # the script itself never moved
```

* **Prefer not to move at all.** `git -C "$dir"`, `make -C`, `tar -C` and a full path say on the line
  itself where the work happens.
* **A script that reads its own neighbours starts from its own folder**, not from wherever it was
  called: `cd "$(dirname "$0")/.." || exit 2`.
* **Unset `CDPATH`, or write `cd ./name`,** in a script that others run: with it set, `cd name` can go
  to another tree and print the path into a `$(...)`.

Failure-mode check: **if this folder did not exist, what would the next line touch?**

## A file name can hold spaces, newlines and a leading dash: never parse `ls`, and end the options [R:a-filename-can-be-anything]

> Written down from ShellCheck SC2045 and SC2035; bash(1) 5.2, Pathname Expansion -- read, and the examples run on bash 5.2.21, 2026-12-21.

Only `/` and the NUL byte are ruled out in a name. Every text list of names is ambiguous.

* **Use a glob, not `ls`**: `for f in ./*`. The `./` also means that no name can start with a dash.
* **For a tree, use NUL-ended names from end to end:**

```bash
find . -name '*.log' -print0 | xargs -0 rm --
find . -name '*.log' -exec rm -- {} +        # or without the pipe
while IFS= read -r -d '' f; do ...; done < <(find . -print0)
```

* **`--` before any name that came from outside**: `rm -- "$f"`, `grep -e "$pat" -- "$f"`,
  `git checkout -- "$f"`.
* **`git` and others quote unusual names in their output.** Use the `-z` form: `git ls-files -z`.
* **Someone else may choose the name**: an upload, an archive, a branch. Treat it as input, and never
  put it in a string that is run (`[R:never-build-a-command-from-text]`).

Failure-mode check: **what happens here to a file named `-rf`, and to one named `a b`?**

## A function's status is that of its last command: return the failure where it happens [R:a-function-returns-its-last-commands-status]

> Written down from Commits acme.sh 787b05ed, f5f2242d; nvm 0bcbb6f, a549731; pi-hole 1d61ab09, 2aa38f4f; bats-core 87380dc -- read 2026-12-23.

| The function ends with | Status | What it hides |
|---|---|---|
| `export_key; if [ -n "$v" ]; then echo ok; fi` | 0 | the export failed |
| `export_key; echo done` | 0 | the export failed |
| `export_key; [ -n "$v" ] && echo ok` | 1 | nothing: the export **worked** |

```bash
export_key() {
    openssl pkcs12 -export ... || return
    if [ -n "$verbose" ]; then echo "exported"; fi
}
```

* **Write `|| return` on the command that matters.** With no number it passes on the status it got.
* **Do not end a function with `[ ... ] && cmd`.** A false test becomes the function's status, and under
  `set -e` it stops the caller. Use `if`, which gives 0 when there was nothing to do.
* **Before a cleanup line, keep the status**: `cmd; rc=$?; rm -f "$tmp"; return "$rc"`.
* **Join steps with `&&`, not `;`**, also in a command sent through `ssh`. With `;` only the last step
  counts, and the later ones run on what the failed one left.
* **Print "done" only after the check.** acme.sh printed Success for an export that had failed.
* **Put single quotes round a trap that reads `$?`.** In double quotes it is read when the trap is set.
* **Test each function with its main command replaced by `false`.**

Failure-mode check: **if the important command here fails, which line turns that into the function's
status?**

`[R:a-declaration-hides-its-commands-exit]` and `[R:a-pipeline-reports-its-last-command]` lose the status on
one line. This loses it across lines.

## Runs of one script overlap: take the lock with a single command that fails for the later run [R:a-lock-is-taken-in-one-step]

> Written down from Commits bats-core e5b6e1b; nvm 67ac28d; pi-hole 165dde9c; dokku 9df45f6a6; pyenv cf6f3c32, for the stale lock -- read 2026-12-23.

Cron starts a second run while the first is slow. Two terminals open together.

```bash
[ -e "$lock" ] || touch "$lock"          # five runs at once: five winners

exec 9>"$lock"                           # Linux: the kernel holds it
flock -n 9 || { echo "already running" >&2; exit 1; }

mkdir "$lock" 2>/dev/null || exit 1      # anywhere: made by exactly one
trap 'rmdir -- "$lock"' EXIT
```

* **Use `flock` where it exists.** The lock goes when the last holder of the descriptor ends, also after
  `kill -9`, so there is no old lock to judge.
* **Close it for what you leave running**: `daemon 9>&- &`. A background child inherits the descriptor and keeps
  the lock after the script is gone.
* **Never delete the file that `flock` locks.** The next run makes a new file with the same name, and both hold
  a lock (reproduced).
* **`mkdir`, or `set -o noclobber` with `>`, is one step.** A test followed by `touch` is two.
* **A lock made of a file outlives a crash.** Give it an age or an owner. To take over an old one, rename it
  first, since only one rename succeeds, and then look at its age again.
* **After waiting for a lock, look again at whether the work is still needed**
  (`[R:a-check-before-the-lock-is-made-again-inside]`).
* **Do not wait for ever**: `flock -w 60`.
* **Test it** by starting ten at once and counting the winners.

Failure-mode check: **if cron starts this twice in one second, what do the two runs share?**

## A script that checks things fails when it found nothing to check, or a tool it needs is missing [R:a-loop-over-nothing-is-not-a-pass]

> Written down from relearn scripts/check.sh, which exits 2 for a missing jq; bash(1) 5.2, Shell Function Definitions and exit -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **Count, print the count, and refuse zero:**

```bash
checked=0; failed=0
for f in ./tests/*.sh; do
    [ -e "$f" ] || continue
    bash "$f" || failed=$((failed+1))
    checked=$((checked+1))
done
echo "checked $checked, failed $failed"
[ "$checked" -gt 0 ] || { echo "nothing was checked" >&2; exit 2; }
[ "$failed" -eq 0 ]
```

* **Check for the tools at the top**: `command -v jq >/dev/null || { echo "jq is missing" >&2; exit 2; }`.
  Status 127 in the middle of a pipeline is easy to lose.
* **Keep "could not check" apart from "failed".** One status for each, both non-zero.
* **Return the count of failures as 0 or 1, never as the status.** A status is one byte, so 256 failures
  exit 0.
* **Prove it can fail** by feeding it one known-bad input, once, on every run or in its own test
  (`[R:evidence-must-discriminate]`).

Failure-mode check: **if every path in this script were wrong, what would it exit with?**

## A loop at the end of a pipe runs in a subshell: its variables and its `exit` stay there [R:a-piped-loop-runs-in-a-subshell]

> Written down from bash(1) 5.2, Pipelines and shopt lastpipe; ShellCheck SC2030 and SC2031; Google Shell Style Guide, Pipes to While -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 5.2 and 3.2.57, dash 0.5.12, zsh 5.9.3 and busybox 1.36.1, 2026-12-23.

In bash, dash and busybox each command in a pipeline runs in its own subshell. Nothing it sets comes back.
zsh runs the last one in the script itself, so there the variable survives and `exit` ends the script.

```bash
failed=0
list | while read -r f; do check "$f" || failed=1; done
exit "$failed"                                   # always 0

while read -r f; do check "$f" || failed=1; done < <(list)
exit "$failed"                                   # right, but list's own status is lost
```

* **Feed the loop by redirection**: from a file, `<<<"$out"`, or `< <(cmd)`. Capturing first keeps the
  producer's status too: `out=$(list) || exit`.
* **An empty here-string is still one line.** `<<<""` runs the loop once with an empty value, so skip
  it: `[ -n "$f" ] || continue`.
* **`exit` inside a piped loop ends the loop**, not the script. So does `return`.
* **A flag that guards a verdict is the dangerous case**: it fails towards green.

Failure-mode check: **is anything set inside this loop read after `done`?**

## A pipeline's status is its last command's, and `pipefail` has a trap of its own [R:a-pipeline-reports-its-last-command]

> Written down from bash(1) 5.2, Pipelines and SIGPIPE; ShellCheck SC2312 -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on zsh 5.9.3, 2026-12-23.

`a | b` exits with the status of `b`. The global rule about checks is
`[R:verdict-survives-the-channel]`; this is how to write the pipeline.

* **Put `set -o pipefail` at the top of a bash script.** The status becomes that of the rightmost
  command that failed. It is off by default, and older `sh` implementations refuse it
  (`[R:the-shebang-names-the-shell-it-needs]`).
* **With `pipefail`, never end a pipeline in a command that stops reading early.** `grep -q`,
  `head` and `sed q` exit at their answer, the producer is killed by SIGPIPE, and the pipeline
  reports 141. It depends on how much was still to be written, so it passes on a small input.

```bash
if producer | grep -q x; then ...          # a match can take the else branch
out=$(producer) || exit                    # the producer's own status
if grep -q x <<<"$out"; then ...           # and then the question
```

* **When each stage matters, read `PIPESTATUS`** on the very next line, copied whole:
  `st=("${PIPESTATUS[@]}")`. Any command in between replaces it. In zsh
  that name is empty: the array is `pipestatus`.
* **Do not answer 141 with `|| true`.** That hides the producer's real failures as well.

Failure-mode check: **if the first command of this pipeline failed, which line would notice?**

## The command inside `<(...)` can fail and nothing sees it: capture it, or `wait` for it [R:a-process-substitution-loses-its-exit]

> Written down from bash(1) 5.2, Process Substitution; ShellCheck SC2312 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 3.2.57, zsh 5.9.3 and ShellCheck 0.11.0, 2026-12-23.

This is the other side of `[R:a-piped-loop-runs-in-a-subshell]`: the usual fix for the lost variable
loses the status.

* **If the output fits in memory, capture it first:**

```bash
out=$(find_targets) || exit
while read -r t; do ...; done <<<"$out"
```

* **If it does not, collect the status after the loop** (bash 4.4 and later):

```bash
while read -r t; do ...; done < <(find_targets)
wait $! || exit                  # find_targets' own status
```

  Before 4.4, and in zsh, that `wait` gives 127 even when all went well. ShellCheck reports the line with
  SC2312 all the same, so disable it there with the reason.
  It must be the next command, since `$!` is only the most recent one. With two substitutions on a line,
  as in `diff <(a) <(b)`, write the first to a temporary file.
* **`diff <(a) <(b)` of two failures is `diff` of two empty inputs**, which is "no difference". A
  comparison used as a check needs both producers' statuses.
* **NUL bytes cannot be held in a variable**, so `find -print0` needs the second form.

Failure-mode check: **if this command printed nothing because it failed, how would the script know?**

## `>` truncates before the command starts: write to a new file, then rename it [R:a-redirect-empties-its-target-first]

> Written down from bash(1) 5.2, REDIRECTION; ShellCheck SC2094 and SC2069 -- read, and the examples run on bash 5.2.21, 2026-12-21.

The shell opens the redirections, left to right, and then runs the command.

* **Never name one file on both sides.** That includes the hidden forms: `grep -v x f | tee f` and
  `cmd < f > f`.
* **Replace a file by renaming**, in the same folder, and only if the command succeeded:

```bash
tmp=$(mktemp "$file.XXXXXX") || exit
sort "$file" > "$tmp" && mv -- "$tmp" "$file" || { rm -f -- "$tmp"; exit 1; }
```

  A reader sees the old file or the new one, never half of either. `mktemp` makes the file private to
  you, so set the mode if others read it.
* **`sort -o f f` and `sed -i`** handle the sort and simple edits. `sed -i` exits 0 when it matched
  nothing (`[R:verdict-survives-the-channel]`).
* **Order matters**: `cmd >log 2>&1` sends both to the log. `cmd 2>&1 >log` sends errors where output
  used to go.
* **`set -o noclobber`** makes `>` refuse an existing file. Use `>|` where you mean it.

Failure-mode check: **if this is killed halfway, what is in the file?**

## A file that others `source` runs under their options, aliases and `IFS`, and must leave them as it found them [R:a-sourced-file-runs-in-the-callers-shell]

> Written down from Commits rbenv a5a1c4d; asdf b7dd291; fzf 4603d54, 1ecfa38, 56100f0; bash-it a336f99; oh-my-bash 098e3ff; nvm b1b3a00, c5ed25a; ohmyzsh 9a67e3b3, 303ae797; direnv fc7d7d1 -- read 2026-12-23.

A prompt, a completion, a version manager and a `lib.sh` are not programs. They are lines typed into somebody
else's shell.

```bash
[ -n "$NVM_DIR" ]            # under the caller's set -u: unbound variable
ls | grep -c x               # their alias or function called grep, not the program
echo "$v" > "$tmp"           # refused under their noclobber, when mktemp has made the file

[ -n "${NVM_DIR-}" ]
command ls | command grep -c x
printf '%s\n' "$v" >| "$tmp"
```

* **Give every variable you do not own a default**: `${NAME-}`.
* **Call programs through `command`.** `\grep` steps past an alias and still runs a function of that name. In
  zsh, use `builtin cd`: there `command cd` looks for a program.
* **Never write `set -e`, `IFS=`, `shopt` or `cd` at the top level** of such a file. The caller keeps them, and
  their shell closes at the next command that fails.
* **Declare `local` for every name in a function**, `IFS` too: `local IFS=:`.
* **Where you need your own options, give the function a subshell for a body**: `f() ( set +eu; IFS=; ... )`.
  Nothing it sets comes back, so print the result.
* **Better: keep the sourced part to the few lines that must change the shell**, and put the rest in a script
  that it runs.
* **Test it loaded into a hostile shell**: `set -euf -o noclobber; IFS=:; alias grep='grep --color=always'`.

Failure-mode check: **what does this line do under `set -u`, and what is different in the caller afterwards?**

An `EXIT` trap that a function sets is the caller's as well: `[R:cleanup-lives-in-an-exit-trap]`.

## A path another user can guess is not a temporary file: use `mktemp`, and rename into place [R:a-temporary-path-is-private]

> Written down from Commits fzf dd60c50, cbc11e4, f7392a8; nvm cb7b66c, f39a6cb; pi-hole c1062f43; dkms 6bd8875 -- read 2026-12-23.

```bash
t=/tmp/build.$$;  gen > "$t"             # a link there first, and gen writes through it

work=$(mktemp -d) || exit                # mode 700, a name nobody knew
trap 'rm -rf -- "${work:?}"' EXIT
gen > "$work/out" && mv -- "$work/out" "$dest/"
```

* **One `mktemp -d` for each run**, and every other name inside it. That also ends the clash between two runs.
* **`$$` is not a secret.** Process numbers are small and visible.
* **Do not count on the kernel.** With `fs.protected_symlinks=1` Linux refuses a stranger's link in `/tmp`. In a
  shared folder without the sticky bit root wrote through it.
* **Check that it worked.** With `t=$(mktemp)` and no check, a full disk leaves `t` empty.
* **Testing for a link and then writing is two steps.** Write the new file elsewhere and rename it. A rename
  replaces a link and does not follow it.
* **As root, do not write into a folder that a service owns.** Its account can swap the file. Do that step as
  the service's user.
* **For an atomic rename, make it in the target's folder**: `mktemp "$dest/.new.XXXXXX"`.
* **`mktemp` gives mode 600.** Set the mode you want before the move.
* **Always write the template with six X** and no suffix. BSD, GNU and busybox agree on little more.

Failure-mode check: **who else can create this name before the script does?**

Removing it again is `[R:cleanup-lives-in-an-exit-trap]`.

## `[ a > b ]` writes a file, `((n++))` can fail, and `08` is not a number [R:a-test-operator-is-not-arithmetic]

> Written down from ShellCheck SC2071 and SC2080; bash(1) 5.2, CONDITIONAL EXPRESSIONS and ARITHMETIC EVALUATION -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on dash 0.5.12, 2026-12-23.

| You wrote | What it does | Write |
|---|---|---|
| `[ "$a" > 9 ]` | creates a file named `9`, true | `[ "$a" -gt 9 ]` |
| `[[ $a > 9 ]]` | compares as text | `(( a > 9 ))` |
| `((n++))` | status 1 when `n` was 0 | `n=$((n+1))` |
| `$((08 + 1))` | error: 08 is octal | `$((10#$x + 1))` |

* **`(( ))` returns 1 when the result is 0.** That is right in an `if` and wrong as a statement
  under `set -e`.
* **`010` is worse than `08`**, because it is accepted and means 8. Months, days and version parts come
  zero-padded.
* **`10#` is not in `sh`.** dash refuses it. There take the zero off first: `${x#0}`.
* **There are no fractions.** `$((1/2))` is 0. Do money and ratios elsewhere, in whole units
  (`[R:money-is-not-a-float]`).
* **Check that a value is a number before comparing it.** `[ "$x" -gt 9 ]` on an empty value prints an
  error and is false, so a guard written that way lets it through.

Failure-mode check: **is this comparing numbers or text, and what is its status when the answer is zero?**

## Use only the options that every version of a tool has, or check which one is there [R:a-tool-has-many-authors]

> Written down from Commits pyenv 68918e69, a944da76; dokku 3ca6245b0; helm 98a6fc5a; asdf 5398d89; bash-it f29a195; direnv 3bb35d3; ohmyzsh 27506acc -- read 2026-12-23.

macOS has the BSD tools and Alpine has BusyBox. The names are the same and the options are not.

```text
BusyBox 1.37:  grep -P           invalid option -- 'P'
               date -d tomorrow  invalid date 'tomorrow'
               date +%N          %N               no error at all
               mktemp ./x.XXXX   Invalid argument     six X are needed
               xargs -d x        invalid option -- 'd'
               find -printf      unrecognized: -printf
```

* **Prefer the form that POSIX has**: `head -n 1`, `sed` to a new file and then `mv`, `awk` for `grep -P`.
* **Write `sed -i.bak`, with the ending attached, and delete the copy.** GNU and BusyBox take it, and
  grafana's Makefile uses it for macOS too. With no copy there is no common form: GNU takes `-i`, BSD takes
  `-i ''`, and each misreads the other's.
* **Use six or more `X` in `mktemp`**, and no `-p`. Write the folder into the template.
* **Test for the ability, not for the system**: run the option once on a known input and read the result. A
  Mac can have GNU tools, and Linux can have BusyBox.
* **Beware of the option that fails without an error.** `date +%N` printed the text `%N`, and arithmetic on
  it fails far away.
* **Run the script in CI on each system that you name**: `macos-latest`, and a container of `alpine`.
* **When a script needs many of these, use another language** (`[R:shell-stays-small-and-checked]`).

Failure-mode check: **has this line ever run on each system that the README names?**

The shell itself is `[R:the-shebang-names-the-shell-it-needs]`.

## Set `LC_ALL=C` on a command whose output, order or character classes the script depends on [R:a-tools-output-depends-on-the-locale]

> Written down from Commits acme.sh 534a1714; testssl.sh da436e7; bats-core 3d638a9, befdb35; nvm 93da659; dkms 808ff52; pyenv d51999ad; ohmyzsh 146461f7 -- read 2026-12-23.

```bash
date +'%a %b'                       # Thu Dec, or Do Dez in German
printf 'b\nA\na\nB\n' | sort        # A B a b under C, a A b B in en_US.UTF-8
printf '%.1f' 1.5                   # 1.5: invalid number in German
case I in [a-z]) echo yes; esac     # yes in bash 3.2 under en_US.UTF-8

LC_ALL=C date +'%a %b'
```

* **`LC_ALL=C`, not `LANG=C`.** `LC_ALL` in the user's environment beats `LANG`. acme.sh sent German dates with
  `LANG=C` in front of the command.
* **Set it on the one command**, not for the whole script. In `C` the text `é` has two characters, and messages
  for the user lose their language.
* **Prefer output made for programs** to a translated sentence: an exit status, `--porcelain`, `-z`, `date +%s`.
* **`sort`, `comm`, `join` and `uniq` in one pipeline need one order.** `comm` over a list that was sorted in
  another locale gives wrong lines.
* **In a pattern that guards something, set `LC_ALL=C` first.** `[a-z]` can take in capitals, as in
  the bash 3.2 of macOS. `[[:lower:]]` and `[[:alnum:]]` take in `é` and `ж` under UTF-8, so
  they are for text and not for a guard.
* **Run the tests once under another language**: `LC_ALL=de_DE.UTF-8`, and `tr_TR.UTF-8` if you change case.

Failure-mode check: **what does this command print on a machine set to German?**

A `git` or `stat` that differs between systems is `[R:the-shebang-names-the-shell-it-needs]`.

## A variable inside a `sed`, `grep` or `[[ =~ ]]` pattern is read as a pattern: match it literally [R:a-value-in-a-pattern-is-a-pattern]

> Written down from Commits nvm 03f74a8, ed2de88; acme.sh 4756183e; pi-hole a3e32d9a, 70f2b26c; git c5fdd6e33 -- read 2026-12-23.

```bash
grep "v20.1.1" list                    # also finds v20.111.1
grep -xF -- "v20.1.1" list             # the line that is exactly this

sed "s/1/$v/" f                        # v=a&b gives a1b; v=a/b and v='a\1b' are errors
new=$v awk '/^X=/ { print "X=" ENVIRON["new"]; next } { print }' f
```

* **`grep -F` for a value**, with `-x` when it is the whole line, and `--` before it. Refuse an empty value,
  which finds every line, and one with a newline, which is two patterns.
* **Compare in the shell where you can**: `[ "$a" = "$b" ]`, or `case $line in "$key"=*)` with the value quoted.
* **Quote the variable inside `[[ ]]` and `${ }`**: `[[ $x == "$v" ]]`, `[[ $x =~ "$v" ]]`, `${path#"$dir"}`.
  Without the quotes it is a pattern. ShellCheck reports the last one (SC2295).
* **Do not build a `sed` replacement from a value.** `&`, the backslash, the delimiter and a newline all count.
  Pass the value to `awk` through the environment. `awk -v v="$x"` reads backslashes.
* **Do not guard a rewrite with hope.** Write to a new file and move it only when the command succeeded
  (`[R:a-redirect-empties-its-target-first]`).
* **Test with a value that holds `. * [ & / \` and a space.**

Failure-mode check: **if this value were `.*`, or `a/b&c`, what would the line match or write?**

The same mistake with a whole command is `[R:never-build-a-command-from-text]`, and in SQL
`[R:a-value-is-bound-never-spliced]`.

## Print a value with `printf '%s\n'`: `echo` reads some of them as options or escapes [R:a-value-is-printed-with-printf]

> Written down from Commits acme.sh 3288c35c, 4756183e; dehydrated 4aa48d3; dkms adc1c43; ohmyzsh a7f4e499; nvm f7280d1; testssl.sh 37dbe14 -- read 2026-12-23.

| `v` holds | `echo "$v"` in bash | in dash, zsh | `printf '%s\n' "$v"` |
|---|---|---|---|
| `a\nb` | `a\nb` | two lines | `a\nb` |
| `-n` | nothing | nothing | `-n` |

* **`printf '%s\n' "$v"` for any value**: JSON, a path, a password, a line of a file you are rewriting.
  `echo "literal words"` is fine.
* **Never put the value in the format.** `printf "$v"` with `100%d` prints `1000`. ShellCheck reports that one
  (SC2059).
* **`echo -e` and `echo -n` are not in every shell**, and under `sh` some print the `-e`. Write the escapes
  in the format of `printf`.
* **bash can be switched**: under `shopt -s xpg_echo` it reads the escapes too.
* **Test under dash.** On a developer's bash the bug does not show.
* **A secret still leaks if `printf` is a program.** In mksh and OpenBSD's `sh` it is not built in, so the value
  stands in the process list. nvm uses `print` there.

Failure-mode check: **what is printed when this value is `-n`, and when it holds `\n`?**

ShellCheck does not report `echo "$v"` under a bash first line. Splitting is `[R:quote-every-expansion]`.

## A pattern that matches nothing is passed on as itself: decide what no files means [R:an-unmatched-glob-is-its-own-text]

> Written down from bash(1) 5.2, Pathname Expansion, shopt nullglob and failglob -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **In a loop, test before use.** It is right in every shell and changes nothing else:

```bash
for f in ./*.log; do
    [ -e "$f" ] || continue
    ...
done
```

* **When files must exist, `shopt -s failglob`** makes an unmatched pattern an error and the command
  does not run. That is the right default for a check: no input is not a pass.
* **Set `nullglob` around the one line that needs it**, filling an array, and never for a script. With
  it, `ls *.log`, `cat *.log` and `grep x *.log` with no match lose their argument, and the last two
  wait on standard input.
* **Say what zero means.** A test runner that found no tests, or a gate that found no files, should fail
  or say so (`[R:a-loop-over-nothing-is-not-a-pass]`).
* **Write `./*.log`, not `*.log`**, so a name that starts with `-` cannot become an option
  (`[R:a-filename-can-be-anything]`).

Failure-mode check: **what does this line do in an empty folder?**

## Clean up in one `trap ... EXIT`, set as soon as there is something to clean [R:cleanup-lives-in-an-exit-trap]

> Written down from bash(1) 5.2, trap -- read, and the examples run on bash 5.2.21, 2026-12-21; extended from commits dokku 8d6a2d3a9; bats-core 87380dc, read 2026-12-23.

```bash
work=$(mktemp -d) || exit
trap 'rm -rf -- "${work:?}"' EXIT
```

* **Set it on the next line** after the thing exists. Single quotes, so the variable is read when the
  trap runs.
* **One trap per signal.** A second `trap ... EXIT` replaces the first, so a script with several things
  to clean calls one `cleanup` function and adds to that.
* **A function that sets a trap replaces its caller's.** Give it a subshell for a body,
  `helper() ( trap ... EXIT; ... )`, and both run. A Dokku helper had left a key file in `/tmp` on every
  call (8d6a2d3a9).
* **It runs on `exit`, on a `set -e` stop and, in bash, on Ctrl-C and SIGTERM.** Under dash a signal
  skips it, so an `sh` script also needs `trap 'exit 143' TERM` and `trap 'exit 130' INT`. Nothing
  runs on SIGKILL or a power cut, so the next start must cope with leftovers.
* **The script keeps its exit status**, unless the trap calls `exit` itself. Do not.
* **Kill what you started, by its id**: `kill "$pid"`, never by name, which also hits someone else's
  process. Then `wait` for it.
* **A subshell does not run its parent's trap**, and `exec` replaces the script, so the trap never runs.

Failure-mode check: **if line three fails, what is left behind?**

## `curl` exits 0 on a 404: use `--fail`, and never run or install what arrived half-way [R:curl-calls-an-error-page-a-success]

> Written down from Commits nvm 11370fe, cac4c8d; bash-it 7a83c56; dehydrated 2d6cb75 -- read 2026-12-23.

| Command | On a 404 | When the line drops |
|---|---|---|
| `curl -s url -o f` | status 0, `f` is the error page | status 18, `f` is a part |
| `curl -sf url -o f` | status 22, no file | status 18, `f` is a part |
| `curl -sf url \| sh` | `sh` runs nothing, status 0 | **runs the part**, status 0 |

```bash
curl -fsSL --retry 3 --max-time 60 -o "$work/x" "$url" || exit
echo "$sha256  $work/x" | sha256sum -c - || exit
mv -- "$work/x" "$dest"
```

* **`-f` always**, and `-S` beside `-s` so that the reason is still printed. `--fail-with-body` keeps the
  server's text when you need it.
* **Download to a temporary name, check, then rename.** nvm had written straight over the installed files, and
  a dropped line left half a program and the message that all was well.
* **Compare a checksum that came another way** than the file did. A login page sent with status 200 passes `-f`.
* **`wget` fails on a 404 and leaves an empty file** under `-O`.
* **If people will pipe your installer into a shell, put it all in a function** and call that on the last line.
* **Give it a limit**: with no `--max-time` it can wait for hours. For a large file use `--speed-limit 1000
  --speed-time 30`, since `--max-time` also ends a download that is going well.

Failure-mode check: **if the server sends a login page with this name, what does the script do with it?**

The status lost in the pipe is `[R:a-pipeline-reports-its-last-command]`.

## `set -e` is off inside anything whose status is tested, all the way down [R:errexit-is-off-inside-a-condition]

> Written down from bash(1) 5.2, SHELL BUILTIN COMMANDS, set -e, and shopt inherit_errexit; ShellCheck SC2310 (optional check) -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 5.2 and 3.2.57, dash 0.5.12, zsh 5.9.3 and busybox 1.36.1, 2026-12-23.

`set -e` is a backstop, not error handling. It is ignored in the test of an `if`, `while` or
`until`, before `&&` or `||`, after `!`, and in every command of a pipeline but the last. Inside a
function called there it is ignored for the **whole body**, and setting it again has no effect.

```bash
set -e
deploy() { build; upload; }
deploy || echo "failed"      # build fails, upload runs anyway
```

* **Handle a failure where it happens.** Write `build || return` inside the function; that works
  however the function is called.
* **To test a function, run it plainly and test its result afterwards**, or make it a script of its
  own: `if bash deploy.sh` runs under that script's own `set -e`.
* **In bash a command substitution does not inherit it.** `x=$(false; echo still ran)` runs on. Bash 4.4 and
  later stop there with `shopt -s inherit_errexit`. dash and zsh stop by themselves, and busybox `sh` runs on
  with no such option, so the same script behaves in two ways.
* **In a script that reports several failures, leave `set -e` off.** Record each status and exit
  non-zero at the end. Say so at the top of the file, so nobody adds it.

ShellCheck reports this only with `enable=check-set-e-suppressed`.

Failure-mode check: **is anything on the call path testing this function's status?**

## Pass values as arguments, never pasted into a string that a shell will run [R:never-build-a-command-from-text]

> Written down from Google Shell Style Guide, Eval; bash(1) 5.2, OPTIONS, -c, and Parameter transformation -- read, and the examples run on bash 5.2.21, 2026-12-21; extended from commits acme.sh 99b153c2, b90c487c; dokku e9dc76a02; pi-hole e001c874, read 2026-12-23.

```bash
bash -c "process $f"                     # f is now code
bash -c 'process "$1"' _ "$f"            # f is a value; _ fills $0
find . -exec sh -c 'process "$1"' _ {} ';'
```

* **No `eval`.** For a command in pieces use an array (`[R:quote-every-expansion]`). For a variable
  chosen by name use an associative array or `declare -n`.
* **`ssh host cmd "$x"` is text too.** ssh joins its arguments with spaces and the remote shell parses the
  result again. Quote for it with `${x@Q}` or `printf %q` when the far shell is bash, or send the
  value on standard input.
* **Reading a file with `.` or `source` runs it.** Do that only with files you wrote. Read settings from
  others line by line, and take only the names you know: a key called `PATH` or `BASH_ENV` is also code.
  acme.sh (99b153c2), Dokku (e9dc76a02) and Pi-hole (e001c874) each ran values that came from outside.
* **`trap`, `xargs sh -c`, `watch`, `su -c`, cron and CI templating** all run strings. A CI expression
  pasted into a script body is the same hole: put it in the environment and read `"$VAR"`.
* **Arithmetic evaluates its text.** `$((x))` and `[[ $x -eq 1 ]]` can run code from an array subscript in
  `x`, so check that it is digits first.
* **Quoting protects the parse, not the meaning.** `--` still matters
  (`[R:a-filename-can-be-anything]`).

Failure-mode check: **who can choose this value, and how many shells will read it?**

## Quote every expansion, and keep a list in an array, never in a string [R:quote-every-expansion]

> Written down from bash(1) 5.2, Word Splitting and Pathname Expansion; ShellCheck SC2086 and SC2068; Google Shell Style Guide, Arrays -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run on bash 3.2.57 and commits direnv f57cba6, 5dc605c, 2026-12-23.

An unquoted expansion is a request to split and glob. It is almost never the request you meant.

* **`"$x"`, `"$(cmd)"`, `"${a[@]}"` and `"$@"`**, everywhere. `$@` and `$*` unquoted split again;
  `"$*"` joins everything into one word. Only `"$@"` passes arguments on as they came.
* **An empty unquoted value disappears.** `[ $x = a ]` becomes a syntax error, and `[ -n $x ]` is
  **true** when `x` is empty.
* **A list is an array:**

```bash
opts="--name 'my file'"; cmd $opts            # the quotes are passed as characters
opts=(--name "my file"); cmd "${opts[@]}"     # two arguments, as written
```

* **Read lines into an array** with `mapfile -t files < <(cmd)`, not `files=($(cmd))`, and mind what
  that does to the status (`[R:a-process-substitution-loses-its-exit]`).
* **Before bash 4.4 an empty array is an error under `set -u`**, on macOS for example. There write
  `${a[@]+"${a[@]}"}`. direnv had to (f57cba6, 5dc605c).
* **Splitting on purpose is rare enough to mark**: a `# shellcheck disable=SC2086` with its reason.

Failure-mode check: **what does this line do if the value holds a space, a `*`, or nothing?**

## Shell is for short glue: ShellCheck every script, and rewrite one that has grown logic [R:shell-stays-small-and-checked]

> Written down from Google Shell Style Guide, When to use Shell; ShellCheck 0.9.0, run over one bad example of each rule in this set -- read, and the examples run on bash 5.2.21, 2026-12-21; corrected from a run of ShellCheck 0.11.0, 2026-12-23.

* **Run `shellcheck` on every script, in the same gate as the other linters.** Turn on the two optional
  checks that matter, in `.shellcheckrc`:

```
enable=check-set-e-suppressed
enable=check-extra-masked-returns
```

* **Never write `shell=bash` in `.shellcheckrc`.** It is believed before the first line of the script, so a
  bashism in a `#!/bin/sh` file is no longer reported.
* **Suppress one line at a time, with a reason**: `# shellcheck disable=SC2086 # split on purpose`.
* **A clean run is not a correct script.** It does not see `eval`, a missing tool, an empty folder, a
  loop that ran zero times, or `pipefail` turning a `grep -q` match into a failure.
* **Google's limit is 100 lines, or any control flow that is not straightforward.** Past that, rewrite now,
  while it is short. Sooner if it needs nested data, JSON beyond one `jq` call, fractions, parallel jobs
  with results, or recovery halfway through.
* **Start every bash script the same way**: the shebang, `set -uo pipefail`, and either `set -e` or a line
  saying why not (`[R:errexit-is-off-inside-a-condition]`).
* **Put the body in `main` and call it on the last line** with `main "$@"; exit`, so an edit to the file
  during a long run cannot change what runs next.

Failure-mode check: **could a colleague say what this script does if its fifth command fails?**

## A script that uses bash says so, is run as bash, and has Unix line endings [R:the-shebang-names-the-shell-it-needs]

> Written down from ShellCheck SC3010, SC3040 and SC3043; Google Shell Style Guide, Which Shell to Use -- read, and the examples run on bash 5.2.21, 2026-12-21.

* **`#!/usr/bin/env bash`** when the script uses anything bash adds. `#!/bin/sh` is a promise to use
  only POSIX, and ShellCheck then holds you to it.
* **`sh script` ignores the shebang.** Call it as `bash script` or run the file itself. Check the
  callers: `package.json`, `Makefile` (whose recipes use `/bin/sh`), Docker `RUN`, cron, CI steps.
* **A bashism inside a condition fails quietly.** The error goes to stderr and the test is just false.
* **Know which bash.** macOS ships 3.2, with no `mapfile`, no associative arrays and no
  `inherit_errexit`. Check `BASH_VERSINFO` at the top if you need more.
* **`grep`, `sed -i`, `date -d`, `readlink -f` and `stat` differ too**, between GNU, BSD and BusyBox. The
  shell is the smaller half of portability (`[R:a-tool-has-many-authors]`).
* **A CRLF in the first line asks for an interpreter that does not exist**, and the message names the
  script. Pin the endings (`[R:pin-eol-for-executable-text]`).

Failure-mode check: **which program will run this file on each machine it is meant for?**

## Choose a download by what the system's programs are, not by `uname -m` [R:uname-names-the-kernel]

> Written down from Commits nvm 779a34e; rustup bd08d35a; Homebrew install 3811bc4; containerd 89de113de, for the same mistake with `/proc/cpuinfo` -- read 2026-12-23.

`uname -m` answers for the kernel. The programs on the disk can be of another kind.

```bash
setarch i686 uname -m                    # i686, on a 64-bit system
od -An -tx1 -j4 -N1 /bin/sh              # 02: a 64-bit program. 01 is 32-bit
```

* **On Linux, read a program that is certainly there.** The fifth byte of an ELF file says 32 or 64 bits,
  and nvm reads it that way. A Raspberry Pi can have a 64-bit kernel with 32-bit programs.
* **On macOS, ask `sysctl hw.optional.arm64`.** A shell under Rosetta makes `uname -m` say `x86_64` on an
  ARM machine.
* **Find the C library as well.** Alpine has musl, and a program built for glibc fails there with "not
  found".
* **Run the program once after the download**, with `--version`, before it replaces the old one.
* **Let the user name the target**, with an option or a variable, and stop with a message for one you do not
  know.

Failure-mode check: **what would this script install in a 32-bit container on a 64-bit machine?**

Tools with one name and several authors are `[R:a-tool-has-many-authors]`.

## In SQLite a column's type is a hint: create every table `STRICT` [R:a-column-type-is-a-hint-unless-strict]

> Written down from SQLite STRICT Tables; SQLite Quirks, Double-quoted String Literals Are Accepted -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

```sql
CREATE TABLE shift (
    id        INTEGER PRIMARY KEY,
    starts_at TEXT    NOT NULL,      -- RFC 3339, UTC
    pay_pence INTEGER NOT NULL
) STRICT;
```

* **`STRICT` on every new table**, from SQLite 3.37. It still converts what converts without loss, so
  `'12'` becomes 12, and refuses the rest.
* **It is chosen at creation.** An existing table has to be rebuilt
  (`[R:a-table-rebuild-can-delete-the-children]`), and its bad values found first with
  `SELECT id FROM t WHERE typeof(n) <> 'integer'`.
* **Strict types are still only five.** There is no date, boolean or decimal, so write the format in a
  comment and parse on read (`[R:parse-dont-validate]`). Money is whole units
  (`[R:money-is-not-a-float]`).
* **Single quotes for strings, double quotes for names.** Compile or configure SQLite with double-quoted
  strings off where you can (`SQLITE_DBCONFIG_DQS_DML` and `SQLITE_DBCONFIG_DQS_DDL`).

Failure-mode check: **what stops a string being stored in this number column?**

## `CHECK` and `UNIQUE` let null through: say `NOT NULL` as well [R:a-constraint-admits-null]

> Written down from PostgreSQL 19 documentation, Constraints; SQLite documentation, table constraints -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on SQLite 3.55.0, PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23.

* **Write `NOT NULL` first, then the check.** `amount INTEGER NOT NULL CHECK (amount > 0)`.
* **For "one live row per user", use a partial unique index**, which says exactly that:

```sql
CREATE UNIQUE INDEX one_live_booking ON booking (shift_id) WHERE cancelled_at IS NULL;
```

* **In SQLite a `PRIMARY KEY` admits null too**, any number of times, unless it is `INTEGER`, or the table is
  `STRICT` or `WITHOUT ROWID`. MySQL has no partial index: use a unique index on an expression that is null
  for the rows to leave out.
* **To count nulls as equal**, PostgreSQL 15 and later take `UNIQUE NULLS NOT DISTINCT`. Elsewhere put a
  unique index on an expression that replaces the null.
* **A foreign key with a null is not checked either.** If the parent is required, say `NOT NULL`.
* **Where the program owns the set of allowed values**, keep that set in one place and parse on read
  (`[R:one-home-per-rule]`). A check constraint that repeats an enum is a second home that needs a
  migration for each change.
* **Test the constraint by breaking it**: one insert per constraint that must be refused, and one of them
  with a null.

Failure-mode check: **which insert proves that this constraint refuses anything?**

## SQLite ignores foreign keys unless each connection switches them on [R:a-foreign-key-is-checked-only-if-switched-on]

> Written down from SQLite Foreign Key Support, sections 2 and 3 -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23.

* **One function opens every connection**, runs `PRAGMA foreign_keys = ON`, **reads it back**, and refuses
  to continue if it is not 1. A pragma that a build does not know is ignored in silence.
* **Never inside a transaction.** Set it straight after opening.
* **Settings that live on the connection**: `foreign_keys`, `busy_timeout`, `synchronous`. A pool must
  set them on every connection it makes. `journal_mode = WAL` lives in the file.
* **After any bulk load or rebuild, run `PRAGMA foreign_key_check`.** It lists the orphans that are there
  already; switching the pragma on does not look for them.
* **Test it through the program's own way of opening the database** by inserting an orphan and expecting a
  refusal (`[R:verify-through-production-path]`).
* **Other databases have switches too.** MySQL takes `SET foreign_key_checks = 0` for a session, and a MyISAM
  table accepts the clause and ignores it. PostgreSQL skips the check under
  `session_replication_role = replica` and, from 18, for a constraint made `NOT ENFORCED`. `NOT VALID` does
  check every new row, and leaves the old ones.

Failure-mode check: **which connections to this file did not go through that function?**

## Joining one row to two lists multiplies them: aggregate each side before joining [R:a-join-multiplies-before-it-sums]

> Written down from PostgreSQL 19 documentation, Table Expressions, Joined Tables -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, 2026-12-23.

```sql
-- each item once per note
SELECT o.id, sum(i.amount) FROM orders o
JOIN item i ON i.order_id = o.id JOIN note n ON n.order_id = o.id GROUP BY o.id;

SELECT o.id, i.total, n.notes FROM orders o
LEFT JOIN (SELECT order_id, sum(amount) AS total FROM item GROUP BY order_id) i ON i.order_id = o.id
LEFT JOIN (SELECT order_id, count(*)    AS notes FROM note GROUP BY order_id) n ON n.order_id = o.id;
```

* **Know how many rows each join gives per row on its left.** At most one: fine. Many, once: fine if that
  is what is being counted. Many, twice: wrong.
* **In the second form an order with no items has a null total**, not 0. Say `coalesce(i.total, 0)`
  (`[R:an-aggregate-over-nothing-is-null]`).
* **`SELECT DISTINCT` and `sum(DISTINCT x)` are not repairs.** The second drops two items that honestly
  cost the same.
* **To ask only whether a related row exists, use `EXISTS`**, which cannot multiply anything.
* **Test with two rows on every side**, and unequal amounts. One row on each side proves nothing
  (`[R:evidence-must-discriminate]`).

Failure-mode check: **for one parent row, how many rows leave this join?**

## Keep generated names inside the database's limit, and keep them different [R:a-long-name-is-cut-without-an-error]

> Written down from Commits gorm 26663ab; mikro-orm 1987833d, 5b866fab; rails 3682aa1016; dbt-core c3b5b88cd; prisma 71b946c49; django 6bdc3c58b6, a5c49174b9; alembic bd07706; typeorm b55a417e, for Oracle's limit; sequelize 5c3b4e3b, for a savepoint -- read 2026-12-23.

PostgreSQL keeps 63 bytes of a name. It cuts the rest and says so in a notice, which a driver seldom shows.
MySQL and Oracle refuse the name with an error.

```sql
CREATE INDEX t_customer_shipping_address_verification_requested_at_customer_idx ON t (a);
-- stored as t_customer_shipping_address_verification_requested_at_customer_
CREATE INDEX IF NOT EXISTS t_customer_shipping_address_verification_requested_at_customer_id2 ON t (b);
-- NOTICE: relation "..." already exists, skipping      and there is no index on b
```

* **Give each index and constraint a short name by hand** in a migration.
* **Where the name is generated, cut it yourself and add a short hash** of the whole name.
* **Count bytes, not characters.** One letter can be more than one byte.
* **Check column aliases.** Two long ones came back as two columns with the same name, and a map keeps one
  of them.
* **Compare with the cut name** when you ask the catalog whether something exists. A name bound as text is
  not cut.
* **Know the limit of each database you support.** It is 63 bytes in PostgreSQL, 64 characters in MySQL, and
  30 bytes in old Oracle versions.

Failure-mode check: **which generated name in this schema is longer than 63 bytes?**

Tool names have the same trouble: `[R:a-tool-name-is-short-and-unique]`.

## Test a migration on a database that already has rows, from the version before [R:a-migration-is-tested-on-old-data]

> Written down from SQLite ALTER TABLE, ADD COLUMN; relearn rule R:seeded-data-needs-a-migration -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on MySQL 9.7.4, 2026-12-23.

* **Keep a database file, or a dump, of each released version**, with awkward rows in it: nulls, duplicates,
  the longest text, a deleted parent. The test opens it with the new program and checks the **rows**, not
  only the schema.
* **Compare the two roads.** The schema of an upgraded database must equal that of a new one.
* **Adding a required column is three steps**: add it nullable or with a default that is true, fill it in,
  then require it. A default of 0 or an empty string that means "unknown" is a sentinel
  (`[R:no-sentinel-values]`).
* **MySQL does not even refuse.** `ADD COLUMN x TEXT NOT NULL` on a table with rows fills in empty text, or 0
  for a number, and reports success.
* **Before a new unique index or check, query for the rows that break it**, and decide what happens to them
  in the migration, not in the error handler.
* **New seed rows need a migration of their own**, and must not bring back what a user deleted.
* **A big backfill runs in batches**, each its own transaction, and can be stopped and started.
* **While old and new programs run together, each step must suit both.** Add first, move the readers, and
  remove in a later release.

Failure-mode check: **which databases has this migration been run on, and what was in them?**

## A migration and its version number commit together, and a shipped one never changes [R:a-migration-runs-whole-or-not-at-all]

> Written down from SQLite Transaction; PostgreSQL 19 documentation, CREATE INDEX; SQLite PRAGMA user_version -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and commit discourse 6820622467, 2026-12-23; for the lock, commits dbmate e1ae745, sea-orm c453c64e, knex e6d5873c, golang-migrate 7208a16, sqlx 0e56a91b and flyway 4a185ebcd, and a run on PostgreSQL 18.7, 2026-12-23.

* **One transaction holds the changes and the new version.** SQLite and PostgreSQL can both roll back
  schema changes. MySQL commits at each one, so there keep one change to a migration.
* **After an error the transaction may still be open.** Roll it back explicitly, and stop the program: do not
  serve requests on a schema you could not reach.
* **A migration is frozen once any database but yours has run it.** Fix it with the next one. Store a hash of
  each and refuse to start when a past one has changed.
* **Refuse a database newer than the program**, with a message that says so. The old program does not know
  what the new columns mean.
* **Two copies starting together must not both migrate.** Take the write lock, then read the version again:
  a list of pending migrations that was made before the lock is old.
* **Release that lock on failure too**, and hold it in a session of its own where a migration builds an index
  `CONCURRENTLY`. That build waits for every open transaction, so with the lock in an open transaction it
  waited until its timeout. With the lock in an idle session it ran.
* **Take a backup first, and try restoring it once.** A down-migration cannot bring back a dropped column.
* **What cannot run in a transaction gets a migration of its own**, written so it can be run again:
  PostgreSQL's `CREATE INDEX CONCURRENTLY`, which can leave an invalid index behind. Start with
  `DROP INDEX CONCURRENTLY IF EXISTS`. `IF NOT EXISTS` is not that: it accepts the invalid index and the
  migration is recorded as done.

Failure-mode check: **if the power fails at the third statement, what does the next start do?**

## A decision and the write it leads to belong in one transaction, or in one statement [R:a-read-then-write-is-one-transaction]

> Written down from PostgreSQL 19 documentation, Transaction Isolation -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and MySQL 9.7.4, 2026-12-23.

In order of preference:

1. **One statement**: `SET v = v - ?1 WHERE id = ?2 AND v >= ?1`, and check the count
   (`[R:a-write-checks-how-many-rows-it-changed]`).
2. **A constraint that makes the bad outcome impossible**: a unique index on the slot, or a
   check that the balance is not negative. It holds for every program that writes there.
3. **A lock taken with the read**: `SELECT ... FOR UPDATE` in PostgreSQL, `BEGIN IMMEDIATE` in SQLite
   (`[R:a-write-transaction-says-so-at-the-start]`).
4. **A version column**: `WHERE id = ?1 AND version = ?2`, and a retry when the count is 0.

* **`BEGIN` alone is not enough.** PostgreSQL's default is Read Committed, where each statement sees the
  latest commit, so the check can be stale by the write.
* **A higher level is not the same promise everywhere.** PostgreSQL at Repeatable Read refuses the second
  write with 40001. MySQL at Repeatable Read, its default, accepts it, and the first is lost.
* **`SELECT ... FOR UPDATE` locks rows that exist.** For "no booking overlaps this one" there is nothing to
  lock, and it needs a constraint or SERIALIZABLE.
* **Never call another service inside the transaction.** It holds the lock for as long as they take.

Failure-mode check: **if two requests run this line by line in step, what is the final value?**

## On a live PostgreSQL table, know which lock a change takes, and set a `lock_timeout` [R:a-schema-change-takes-a-lock]

> Written down from PostgreSQL 19 documentation, ALTER TABLE, CREATE INDEX and Explicit Locking -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0 and commits discourse 6820622467; strong_migrations 422c28d, 2026-12-23.

* **`ALTER TABLE` takes `ACCESS EXCLUSIVE` unless its documentation says otherwise.** That stops reads
  too. Many forms hold it for a moment only, but it still has to **get** the lock, and everyone who arrives
  while it waits is queued behind it.
* **`SET lock_timeout = '3s'`** before the change, and try again later if it fails. This turns an outage into
  a failed migration.
* **Indexes: `CREATE INDEX CONCURRENTLY`.** The plain form blocks writes until it is done. The concurrent
  one cannot run in a transaction, and it waits for older transactions to end.
* **`lock_timeout` is wrong for that one.** The wait counts as a lock, so the timeout stops the build and
  leaves an invalid index, which slows writes and serves no query. Set it to 0 there. Then drop the index
  before each new try: `CREATE INDEX CONCURRENTLY IF NOT EXISTS` finds the invalid one and reports success.
  Discourse now demands the drop (6820622467).
* **Constraints in two steps**: `ADD CONSTRAINT ... NOT VALID` skips the scan and checks new rows, then
  `VALIDATE CONSTRAINT` scans under a lock that lets reads and writes go on. In between, any update of an old
  row that breaks a check fails, even of another column. From 18 this works for `NOT NULL` as well.
* **A foreign key locks both tables** against writes, the parent too.
* **A column with a constant default does not rewrite the table.** One computed for each row, such as
  `gen_random_uuid()` or `clock_timestamp()`, does. So do an identity or `serial` column, a `STORED` generated
  one, and a change of type, except to a longer `varchar` or to `text`.
* **Do not mix a lock and a backfill** in one transaction. The lock is held until the last row.
* **SQLite is simpler and stricter**: one writer, and a change waits for it like any other write.

Failure-mode check: **what can other sessions not do while this runs, and for how long?**

## A list bound one parameter per item has a limit: send an array, or send it in parts [R:a-statement-has-a-limit-on-its-parameters]

> Written down from Commits gitea c6e1a45dd; immich e26229809; keycloak a27346ad57; paperless-ngx e35452bee; django 1b823b8f18, 211b631427; rails 795c0f8205, 029d05fb43; SQLite Limits -- read 2026-12-23.

| Database | Most parameters in one statement |
|---|---|
| PostgreSQL, MySQL | 65,535 |
| SQLite | 32,766 by default, 999 before 3.32. Each build can differ |
| SQL Server | 2,100 |
| Oracle | 65,535; 1,000 items in one `IN` list |

```sql
SELECT id FROM item WHERE id = ANY ($1);                        -- PostgreSQL: one array
INSERT INTO item (id, v) SELECT * FROM unnest($1::int[], $2::int[]);
SELECT id FROM item WHERE id IN (SELECT value FROM json_each(?1));   -- SQLite: one JSON text
```

* **An insert multiplies**: 40,000 rows of two columns are 80,000 parameters.
* **Where there is no array, send parts of a fixed size.** Put them in one transaction if they must all happen
  or none. Merge the results yourself: `ORDER BY`, `LIMIT` and `count` hold for one part only.
* **`NOT IN` cannot be cut into parts.** Each part returns what the others exclude. Use a temporary table.
* **Ask first why the program holds the list.** Ids that came from a query belong in a join. paperless-ngx sent
  the id of every document to exclude nothing.
* **Decide what an empty list means** before you build the text.
* **Test with more items than the limit**, on the database you use in production.

Failure-mode check: **how long is this list for the largest customer, and what is the limit here?**

Binding itself is `[R:a-value-is-bound-never-spliced]`.

## Rebuilding a SQLite table with foreign keys on can delete its child rows: switch them off first [R:a-table-rebuild-can-delete-the-children]

> Written down from SQLite ALTER TABLE, section 7, Making Other Kinds Of Table Schema Changes; SQLite Foreign Key Support, section 5 -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from SQLite ALTER TABLE and a run on SQLite 3.55.0, 2026-12-23.

SQLite can add, rename and drop a column in place, and from 3.53 also set or drop `NOT NULL` and add or drop
a `CHECK`. For a type, `UNIQUE`, a foreign key or `STRICT`, the table is rebuilt. SQLite documents the
order, and it matters:

```sql
PRAGMA foreign_keys = OFF;          -- outside the transaction, or it does nothing
BEGIN IMMEDIATE;
CREATE TABLE shift_new (...) STRICT;
INSERT INTO shift_new (id, starts_at) SELECT id, starts_at FROM shift;
DROP TABLE shift;
ALTER TABLE shift_new RENAME TO shift;
-- recreate every index, trigger and view that the old table had
PRAGMA foreign_key_check;           -- any row here: ROLLBACK
COMMIT;
PRAGMA foreign_keys = ON;           -- and read it back
```

* **What the `DROP` does follows `ON DELETE`.** With `CASCADE` the children are deleted, and with `SET NULL`
  they lose their parent, both with no error. With neither, the drop is refused, and a script that goes on
  after the error commits a half-made change.
* **Make the new table, then rename it to the old name.** Renaming the old one out of the way first
  repoints the other tables' references at it (reproduced).
* **Name the columns in the copy.** `SELECT *` depends on their order.
* **A migration runner that opens its transaction before your file runs has made the first line useless.**
  Check that it has a way to switch this off.
* **Indexes and triggers go with the dropped table.** Compare `sqlite_schema` before and after.
* **Count the rows in every child table before and after**, in the migration's test.

Failure-mode check: **how many child rows were there before, and how many now?**

## A value reaches SQL as a bound parameter, and a name comes from a list in the code [R:a-value-is-bound-never-spliced]

> Written down from OWASP SQL Injection Prevention and Query Parameterization Cheat Sheets -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

```rust
conn.query_row("SELECT name FROM user WHERE id = ?1", [id], ..)      // a value
let col = match sort { Sort::Name => "name", Sort::Joined => "joined_at" };
let sql = format!("SELECT id FROM user ORDER BY {col}, id");         // a name, from the code
```

* **Bind every value**, including numbers, dates and ones from your own database. A stored value was
  somebody's input once.
* **A parameter stands for a value only.** Table names, columns, `ASC` and keywords need a fixed list in
  the code: match the request to it and use the constant, never the request's text.
* **`ORDER BY ?` is the quiet one.** It is legal, and sorts by the same constant for every row.
* **Bind a list one placeholder per item**, or as an array where the database has them. Decide what an
  empty list means before building `IN ()`.
* **`LIKE` with a bound value still reads its `%` and `_`.** Escape them and name the character with
  `ESCAPE` (`[R:search-text-is-escaped-for-like]`).
* **An ORM's raw fragment is a string too.** So is text put together inside a stored procedure.

Failure-mode check: **is any part of this statement's text chosen outside this source file?**

## An `UPDATE` that matched nothing succeeds: check the count, and put the condition in it [R:a-write-checks-how-many-rows-it-changed]

> Written down from PostgreSQL 19 documentation, UPDATE, Outputs -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

* **Name the count you expect.** For one row, anything but 1 is an error with the id in it. In code, make
  the helper that runs a write return the count and mark it as must-use.
* **Put the business condition in the statement**, and let the count be the answer:

```sql
UPDATE shift SET booked_by = ?1 WHERE id = ?2 AND booked_by IS NULL;   -- 1: yours. 0: taken.
```

  That needs no earlier read, so there is no gap for someone else to act in
  (`[R:a-read-then-write-is-one-transaction]`).
* **`RETURNING` gives you the row as it was written** and saves a second read.
* **By hand, start with `BEGIN`**, run the `SELECT count(*)` with the same `WHERE`, then the write, compare
  the two numbers, and only then commit.
* **MySQL counts rows changed, not rows matched, by default**, so writing the same value reports 0.

Failure-mode check: **what does the caller see if this matched no row, and if it matched them all?**

## In SQLite begin a writing transaction with `BEGIN IMMEDIATE`, and expect to retry [R:a-write-transaction-says-so-at-the-start]

> Written down from SQLite Transaction, DEFERRED and IMMEDIATE; SQLite Result Codes, SQLITE_BUSY_SNAPSHOT; PostgreSQL 19 documentation, Transaction Isolation -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; extended from commits gitea a7d313ab9; immich dc3d6eeec, read 2026-12-23; corrected from a run on PostgreSQL 19.0, 2026-12-23.

* **`BEGIN IMMEDIATE` whenever the transaction may write.** It takes the write lock first, so the timeout
  applies there and the reads are current. In rusqlite, `TransactionBehavior::Immediate`; many drivers
  default to deferred.
* **Set a busy timeout on every connection** (`[R:a-foreign-key-is-checked-only-if-switched-on]` lists
  the others). Without one the first clash is an error.
* **Keep it short.** SQLite has one writer at a time, so a slow transaction is everyone's wait.
* **Do slow work before `BEGIN`**: receive the upload, hash it, store the file. Gitea stored attachments
  inside the transaction, and one slow client held the write lock for everyone.
* **End the transaction when its owner dies.** A backup that failed in immich left `pg_dump` idle in a
  transaction, and its table locks stayed. PostgreSQL ends such a session for you with
  `idle_in_transaction_session_timeout`.
* **A retry repeats the whole transaction**, reads included, from the beginning, a bounded number of times.
  Repeating only the failed statement keeps the old decision.
* **PostgreSQL has the same duty** at Repeatable Read and SERIALIZABLE: SQLSTATE 40001 means run it again.
  So does a deadlock, 40P01.
* **Nothing outside the database happens inside a transaction that may be retried**: no email, no payment.

Failure-mode check: **if this fails with busy or 40001, what runs again, and from where?**

## `sum` over no rows is null, and a grouped query over no rows is no row at all [R:an-aggregate-over-nothing-is-null]

> Written down from PostgreSQL 19 documentation, Aggregate Functions; SQLite Built-in Aggregate Functions -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

* **`COALESCE(sum(x), 0)`** where zero is the true answer. For `max`, `min` and `avg` there usually is no
  answer, so read the null into an optional type and say so.
* **Null spreads through arithmetic.** `balance - NULL` is null, and a check that compares it passes
  (`[R:a-constraint-admits-null]`).
* **`count` is the only one that gives 0.** `count(*)` counts rows and `count(x)` counts rows where `x` is
  not null.
* **`avg(x)` leaves the nulls out of both halves.** If they mean zero, average `COALESCE(x, 0)`.
* **To report a zero for each day or practice, start from the list of them** and left join the facts
  (`[R:an-outer-join-is-undone-by-where]`).
* **In SQLite `total(x)` gives 0.0**, a float: not for money.

Failure-mode check: **what does this return on the first day, before there is any data?**

## Read the query plan: a function, a wrong leading column or a `LIKE` leaves the index unused [R:an-index-is-used-only-if-the-plan-says-so]

> Written down from SQLite EXPLAIN QUERY PLAN; SQLite Foreign Key Support, section 3; PostgreSQL 19 documentation, Constraints, Foreign Keys -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, SQLite 3.55.0 and MySQL 9.7.4, and the PostgreSQL 18 release notes, 2026-12-23.

```sql
WHERE date(at) = '2026-01-01'                         -- SCAN
WHERE at >= '2026-01-01' AND at < '2026-01-02'        -- SEARCH ... USING INDEX
```

* **Leave the column bare** and move the work to the other side. If you must filter on `lower(email)`,
  index that expression.
* **An index on `(a, b)` serves `a`, and `a` with `b`.** Do not count on it for
  `b` alone. PostgreSQL from 18, and SQLite once `ANALYZE` has run, can skip through it when `a` has few
  different values (5 in a test on PostgreSQL); with many the table is scanned. Put the columns
  tested with `=` first, then the range.
* **Index every foreign key's child column.** Neither SQLite nor PostgreSQL does it for you (MySQL
  does), and each delete of a parent scans the child table without it: on PostgreSQL, 100 deletes over
  300,000 child rows took 2.9 s without the index and 2 ms with it.
* **Look at the plan on data of a real size.** `EXPLAIN QUERY PLAN` in SQLite; `EXPLAIN (ANALYZE, BUFFERS)` in
  PostgreSQL, which **runs** the statement, so wrap a write in a transaction and roll it back.
* **A scan of a small table is correct.** Do not force an index there.
* **Pin a plan that matters with a test** that fails on `SCAN` for the named query.
* **Each index slows every write.** Drop one that nothing uses.

Failure-mode check: **what does the plan say, on how many rows?**

## A condition on the right table belongs in `ON`, or the `LEFT JOIN` becomes an inner one [R:an-outer-join-is-undone-by-where]

> Written down from PostgreSQL 19 documentation, Table Expressions, Joined Tables; Aggregate Functions, count -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

An unmatched left row has null in every right column, and `null = x` is not true, so `WHERE` drops it.

```sql
SELECT p.id, count(b.id)
FROM practice p
LEFT JOIN booking b ON b.practice_id = p.id AND b.status = 'open'   -- here
WHERE p.active = 1                                                  -- left table only
GROUP BY p.id;
```

* **Conditions on the right table go in `ON`. Conditions on the left table go in `WHERE`.** A left-table
  condition in `ON` removes no rows at all.
* **The exception is `WHERE right.id IS NULL`**, which asks for the unmatched. Test a column that is
  `NOT NULL`, and prefer `NOT EXISTS`.
* **`count(right.id)`, not `count(*)`.**
* **A later inner join undoes it as well**, when it joins on a column of the right table.
* **If you want only matched rows, write `JOIN`**, so the next reader is not misled.

Failure-mode check: **does a left row with no match appear in the result, and with what count?**

## `NOT IN` over a set holding one null returns no rows: use `NOT EXISTS` [R:not-in-with-a-null-matches-nothing]

> Written down from PostgreSQL 19 documentation, Subquery Expressions, NOT IN -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21.

A comparison with null is neither true nor false, and `WHERE` keeps only true.

```sql
-- one order with a null customer_id, and this finds nobody
SELECT id FROM customer WHERE id NOT IN (SELECT customer_id FROM orders);

SELECT id FROM customer c
WHERE NOT EXISTS (SELECT 1 FROM orders o WHERE o.customer_id = c.id);
```

* **`NOT EXISTS` for "has none"**, always. It is right whether or not the column can be null today.
* **Say what a null means in any `<>` or `NOT`.** `IS DISTINCT FROM` compares nulls as values; it is in
  PostgreSQL, and in SQLite from 3.39 (`IS NOT` in any version).
* **`= NULL` is never true.** Use `IS NULL`. A bound parameter that is null has the same problem.
* **Make the column `NOT NULL`** unless absence means something, and then write down what it means
  (`[R:a-constraint-admits-null]`).

Failure-mode check: **what does this filter do with a row where the column is null?**

## PostgreSQL cannot store the character U+0000 in text: remove it or refuse it where the text arrives [R:postgres-text-refuses-the-nul]

> Written down from Commits synapse 0bcae8ad5, f78b68a96, 4325be1a5; mattermost c47f72640; paperless-ngx d2f710222; keycloak df9c635b35; metabase 091c4a68d8; sequelize 7cb7394e; rails 89e6f85413 -- read 2026-12-23.

The character is legal in JSON, in Rust, Java, Python and JavaScript strings, and in UTF-8.

| Stored where | `a`, NUL, `b` |
|---|---|
| PostgreSQL `text` | refused |
| PostgreSQL `jsonb` | refused, 22P05 |
| PostgreSQL `json` | **accepted, and `->>` fails later** |
| PostgreSQL `bytea`, MySQL `text` | stored |
| SQLite `TEXT` | stored, and `length()` says 1 |

* **Decide in one place, where the text enters**, and use a type for the result. Synapse checked each field and
  had missed one.
* **Look at the decoded text, not the JSON.** There it is written `\u0000`, in object keys too.
* **Refuse it in a name or an identifier.** Remove it from a document, a log or an error text, where the rest
  is worth keeping.
* **Clean it before you compare, hash or check for duplicates**, or two different inputs become one.
* **One bad row must not stop a queue.** Store the failure in a form that cannot fail for the same reason.
* **Limit by bytes where the column counts bytes.** Such errors arrive together with texts that are too long.
* **Put a NUL in the test data** of everything that stores a user's text.

Failure-mode check: **what happens to a request whose text holds `\u0000`, and to the next one?**

## `INSERT OR REPLACE` deletes the old row first: use `ON CONFLICT DO UPDATE` [R:replace-is-a-delete]

> Written down from SQLite ON CONFLICT clause; SQLite UPSERT -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on MySQL 9.7.4, 2026-12-23.

```sql
INSERT INTO setting (key, value) VALUES (?1, ?2)
ON CONFLICT (key) DO UPDATE SET value = excluded.value;
```

* **Name the conflict target.** Then only that clash is an update, and a clash on any other unique column is
  still an error. `REPLACE` deletes every row it clashes with, so one insert
  can remove several.
* **MySQL's `ON DUPLICATE KEY UPDATE` has no target.** A clash on any unique key updates that row, which may
  not be the one you meant.
* **Delete triggers do not run** for those deletes unless `recursive_triggers` is on, so an audit trigger
  misses them.
* **`INSERT OR IGNORE` hides more than duplicates.** It also skips a row that breaks `NOT NULL` or `CHECK`.
  Write `ON CONFLICT (key) DO NOTHING` when a duplicate is the only thing to ignore.
* **`DO NOTHING ... RETURNING` returns no row on a conflict**, so read the existing one separately.
* **An upsert that must not overwrite newer data** adds
  `WHERE excluded.updated_at > setting.updated_at`.

Failure-mode check: **what happens to the columns and the child rows that this statement does not mention?**

## Transactions that change the same rows take them in the same order, or one is killed [R:rows-are-locked-in-one-order]

> Written down from Commits mattermost b70f1d859; keycloak 2a95d0abfa; metabase 420f9f0092; discourse dd4650d609; mastodon 1a22eff1e; coolify d9ab3d1e8 -- read 2026-12-23.

```sql
-- session A: rows 1, 2        session B: rows 2, 1        one ends with 40P01
SELECT id FROM item WHERE id = ANY ($1) ORDER BY id FOR UPDATE;   -- first, in both
UPDATE item SET v = v + 1 WHERE id = ANY ($1);
```

* **Sort by the key before the loop**, or lock all the rows with one ordered `SELECT ... FOR UPDATE`. One
  `UPDATE` over many rows promises no order.
* **Order the tables too.** Write down which comes first, for example the parent before the child.
* **Take the strong lock at once.** Two sessions that read with `FOR SHARE` and then update the same row block
  each other (reproduced). Use `FOR UPDATE` for a row you will write. In
  PostgreSQL `FOR NO KEY UPDATE` is enough while the key stays the same. `FOR UPDATE` on a parent also made
  the insert of a child row wait.
* **Touch only the rows that change**, and do what can wait after the commit: counters, statistics, the
  search index. Discourse and Mastodon moved such an update out of the transaction.
* **MySQL also locks the gap where a missing row would be**, at its default level. Look the rows up first and
  delete by primary key, or use Read Committed. SQL that is safe on PostgreSQL can deadlock there.
* **Still run it again.** 40P01, and 1213 in MySQL, mean the whole transaction is gone
  (`[R:a-write-transaction-says-so-at-the-start]`).
* **Test with two sessions and the ids reversed.**

Failure-mode check: **who else writes these rows, and in which order do they reach them?**

A lock outside the database counts as well: paperless-ngx held a file lock and a row lock in two orders.

## Without `ORDER BY` on a unique key, any order and any page can come back [R:rows-have-no-order-unless-asked]

> Written down from PostgreSQL 19 documentation, Sorting Rows, and LIMIT and OFFSET -- read, and the examples run on SQLite 3.45.1 where a result is quoted, 2026-12-21; corrected from a run on PostgreSQL 19.0, 2026-12-23.

* **End every `ORDER BY` with a unique column**: `ORDER BY created_at DESC, id DESC`. Any `LIMIT`,
  `OFFSET` or "first row" needs it.
* **Page by the last key seen, not by `OFFSET`.** An insert between two pages moves every row, and a large
  offset reads and throws away everything before it.

```sql
SELECT id, created_at FROM event
WHERE (created_at, id) < (?1, ?2)
ORDER BY created_at DESC, id DESC LIMIT 50;
```

* **The page key is `NOT NULL`.** A row whose `created_at` is null compares as unknown and is on no page.
* **An `ORDER BY` in a subquery or a view does not order the outer query.**
* **"The latest row per group" needs a rule for ties**: `row_number() OVER (PARTITION BY g ORDER BY at DESC,
  id DESC)`, then keep 1.
* **Clocks tie and go backwards.** If order matters, store a sequence.
* **In a test, compare sets, or sort first**, unless order is the thing under test.

Failure-mode check: **if two rows tie here, which one comes first, and who decided that?**

## Escape `%`, `_` and the escape character in text that a user searches for [R:search-text-is-escaped-for-like]

> Written down from Commits discourse 20c48bef71, 2a7085d05a; zitadel 8bc56f6fe; strapi 5515b29fed; mastodon 8152584cf; metabase 90b3db6dec; hibernate-orm e17cdef9c4 -- read 2026-12-23.

Binding stops the text from being SQL. It is still a pattern.

```sql
SELECT n FROM f WHERE n LIKE 'report_1.pdf';                  -- report_1.pdf and reportX1.pdf
SELECT n FROM f WHERE n LIKE 'report\_1.pdf' ESCAPE '\';      -- report_1.pdf
SELECT n FROM f WHERE n LIKE '%' || '%' || '%';               -- every row
```

* **Escape the escape character first**, then `%` and `_`. In the other order you escape your own.
* **Write `ESCAPE` each time.** PostgreSQL has a backslash by default. SQLite has none, and there the
  escaped text matched nothing.
* **Use `!` as the escape character if the query must run on MySQL too.** There a backslash also escapes the
  quote, so `ESCAPE '\'` does not parse. `!` ran on SQLite and PostgreSQL. MySQL was not run.
* **If you want no pattern, use none**: `=`, or `instr(n, ?1) > 0` in SQLite and `strpos` in PostgreSQL. Both
  tell capitals from small letters, and SQLite's `LIKE` does not.
* **Never use `LIKE` for a decision about access.** A user named `_` matches every name of one letter.
* **Put it in one function** that takes the text and returns the pattern. An ORM's `contains` may do it or
  not, so test it with `_`.
* **Refuse a very short search on a large table.** A pattern that begins with `%` cannot use an ordinary
  index.

Failure-mode check: **what does this search return for a single `_`?**

The binding is `[R:a-value-is-bound-never-spliced]`.

## A future can be dropped at any await, so whatever must finish together never spans one [R:a-dropped-future-stops-at-its-await]

> Partly held by pack-test:held::testing::cancel_everywhere + pack-detector:ast-grep[cancel-unsafe-in-select] where the controls pack is installed; a cancelled future that no such test covers is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits neon 517a3d0d; helix 385a6b5a; jsonrpsee 5c65daf; qdrant 4fce0037f; sqlx f38c739f; moka 3cb2529 -- read 2026-12-23, for what was added that day.

Cancelling in async Rust is dropping. `select!` drops the branches that lost, `timeout` drops what was
too slow, and `abort` drops the task. The code stops at the `.await` it was waiting in: nothing after
it runs, and only destructors do.

```rust
tokio::select! {
    read = stream.read_exact(&mut header) => read?,   // loses: the bytes so far are gone
    () = stop.cancelled() => return Ok(()),
};
```

* **Look up "Cancel safety"** in the documentation of each call used as a `select!` branch.
  `mpsc::Receiver::recv` and `read` are safe. `read_exact`, `read_to_end`, `write_all` and a lock's
  place in the queue are not.
* **Keep the state outside the future.** A framed reader (`tokio_util::codec`) owns its buffer, so a
  dropped `next()` loses nothing. A future that must go on is pinned outside the loop and polled as
  `&mut future`.
* **`send(value)` that is cancelled drops the value.** Take the place first with `reserve().await`,
  then send, which cannot wait.
* **Give a change that must finish its own task**, and wait on its handle. Dropping the handle does
  not stop the task, so the waiter may be cancelled and the work is not.
* **Clean up in `Drop`, not on the last line.** `Drop` cannot wait, so it hands over anything slow.
* **Record what must be undone before the `.await` that does it.** If `Drop` undoes only what a
  counter or a flag says was done, and the code sets that flag after the reply, a future dropped in
  between undoes nothing.
* **If one task works for a group, its end must not strand the group.** In neon the first caller took the whole
  batch and was then cancelled, and the others waited for an answer that nobody was making. Give the batch
  to a task of its own, or let `Drop` put the rest back.
* **Test every stopping point**: poll a fresh future once, twice, three times and so on, drop it each time,
  and check the state.
* **A database transaction rolls back when dropped, if the driver recorded that it began.** sqlx for
  PostgreSQL raised its depth after the reply to `BEGIN`. A future dropped while it waited put a
  connection with an open transaction back in the pool (f1e94ec3, fixed in 0.9.1). Calls to other
  systems do not roll back at all.

Failure-mode check, for each `.await` inside a future that can be dropped: **if this is the last line
that ever runs, what is left half done?**

## Work started for each item of a list has a limit on how many run at once [R:a-fan-out-has-a-limit]

> Partly held by lint:clippy::disallowed_methods[R:a-fan-out-has-a-limit] + type:held::tasks::Tasks where the controls pack is installed; whether the limit suits the system that is called, and `for_each_concurrent(None, ..)` is held by this instruction alone, and without the pack so is the whole rule.

A task is cheap, and what it holds is not. Ten thousand tasks are fine. Ten thousand connections are an
outage, and it happens at the other end.

```rust
let results: Vec<_> = futures::stream::iter(ids)
    .map(|id| fetch(&client, id))
    .buffer_unordered(MAX_AT_ONCE)
    .collect()
    .await;
```

* **Use `buffer_unordered(n)`** for a list, and `buffered(n)` where the results must keep their order.
* **Use a `Semaphore` where the work begins in many places**: `acquire_owned().await`, and move the
  permit into the task, so that it is given back however the task ends.
* **Take the permit before the spawn** where the tasks themselves would use too much memory. Taken
  inside, it limits the work and not the number of waiting tasks.
* **Set the number from what is being protected**, such as the size of a connection pool or a quota,
  and name it. It is a decision, not a detail.
* **Decide what one failure does.** `try_join_all` and `try_buffer_unordered` drop the rest, which
  stops them half way (`[R:a-dropped-future-stops-at-its-await]`).
* **An `await` in a `for` loop is a limit of one.** If that is meant, it is the simplest form.

Failure-mode check, for each fan-out: **with a list a thousand times longer, what runs out first?**

## Choose a channel by what happens when the reader falls behind, and handle each way that a receive ends [R:a-lagging-receiver-is-not-a-closed-one]

> Partly held by lint:clippy::disallowed_methods[R:a-lagging-receiver-is-not-a-closed-one] + type:held::events::Events where the controls pack is installed; what the program does about the missed events is held by this instruction alone, and without the pack so is the whole rule.

```rust
loop {
    match events.recv().await {
        Ok(event) => apply(event),
        Err(RecvError::Lagged(missed)) => { warn(missed); reload().await?; }
        Err(RecvError::Closed) => break,
    }
}
```

`while let Ok(..)` treats both errors as the end. The first burst that outruns the reader then stops
it, with no message, and the service goes on without it.

| Channel | A reader that is too slow means |
|---|---|
| `mpsc`, bounded | the sender waits, so the delay reaches whoever produces |
| `broadcast` | the oldest messages are lost, and the reader is told how many |
| `watch` | only the newest value is seen, and the rest never existed for this reader |
| `oneshot` | does not apply: one value, or the sender was dropped |

* **State and events are different.** "The current configuration" is a `watch`. "An order arrived" is
  an `mpsc`. An event sent through a `watch` is lost, and state sent through an `mpsc` arrives stale.
* **After `Lagged`, reload the whole state**, since the changes that would have led to it are gone.
* **Handle a failed `send`.** It means that no receiver exists any more, which is often the only sign
  that a worker died.
* **Bound it, and choose what a full channel does**
  (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`): wait, refuse with `try_send`, or drop
  and count.

Failure-mode check, for each `recv` loop: **which of its exits means that everything is finished, and
which means that something went wrong?**

## Put a lock inside a type whose methods are not async, so that no guard can cross an await [R:a-lock-is-hidden-behind-sync-methods]

> Partly held by lint:clippy::disallowed_types[R:a-lock-is-hidden-behind-sync-methods] + type:held::locked::Locked + lint:clippy::await_holding_lock where the controls pack is installed; a call back into the same locked value from inside its own closure is held by this instruction alone, and without the pack so is the whole rule.

Whether a guard crosses an `.await` is a property of every place that locks. Hide the lock, and it
becomes a property of one small type.

```rust
#[derive(Clone, Default)]
pub struct Sessions(Arc<std::sync::Mutex<Vec<Session>>>);

impl Sessions {
    pub fn add(&self, session: Session) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).push(session);
    }
}
```

No method is `async` and none returns a guard, so a caller has nothing to hold across a wait.

* **Use the standard mutex for data in memory.** It is held for a few instructions, and that is not
  blocking in any sense that matters.
* **Use `tokio::sync::Mutex` only where the wait is the point**, as with one connection used in
  turns. A task that owns the connection and takes commands by channel is often simpler, and it can
  be asked to stop.
* **Never hold either across a call to another service.** Everyone who needs the lock then waits for
  that service.
* **Read, release, wait, then lock again and check**: after the wait the data may have changed.
* **Do not call back into your own type, or run a caller's closure that can, with the lock held.**
  Neither mutex can be locked twice by one owner.
* **Wake a waker, and drop a value you were given, after the guard is gone.** Both run someone else's
  code, which may want the same lock. Move them out under the lock, release it, then wake or drop.
  tokio fixed this deadlock in five of its own types in 2026 (11d1ca09, 3536cd69, 55fbab70, 6303e188,
  babd90de).
* **Take the value out with `let` before you match on it.** In `if let Some(h) = m.lock().unwrap().remove(&id)`
  the guard lives until the end of the body, and also in `match` and `while let`. Edition 2024 frees it only for
  the `else` (run on Rust 1.96, both editions). A `let` line or a plain `if` frees it at once. tauri called a
  handler in such a body, and the next command waited for ever (66f873d).
* **In a `Drop`, never `unwrap` a lock.** After a panic elsewhere it is poisoned, and a second panic
  while unwinding ends the process. Use `PoisonError::into_inner`, or return.
* **Keep `clippy::await_holding_lock` on** for the code that still locks directly. It is on by default, and
  does not report a `tokio::sync` guard.

Failure-mode check, for each lock: **can a caller of this type hold the guard while it waits?**

## A hand-written poll stores the waker of its latest call, and takes it back when the future is dropped [R:a-poll-keeps-the-latest-waker]

> Partly held by lint:clippy::disallowed_methods[std::task::Context::waker] + pack-test:held::testing::wakes_the_last_waker where the controls pack is installed; a `Poll::Pending` returned with no waker stored is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits quinn 933efede, cdd79406, 8fe66c31; hyper 743a3ba0; sqlx c0ec9c0b, ea37ec4a; tokio 471d65de -- read 2026-12-23; extended from commits h2 4549c4f, 30998f2; wasmtime b6eef2233; polars ab2624867, read 2026-12-23.

A future that returns `Pending` must have arranged for someone to wake it. The waker belongs to the
task that polled last, and a future can move between tasks, so an earlier waker wakes the wrong one.

```rust
fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
    let mut state = self.shared.lock();
    if state.ready { return Poll::Ready(()); }
    match &mut state.waker {
        Some(waker) => waker.clone_from(cx.waker()),       // not: if waker.is_none()
        None => state.waker = Some(cx.waker().clone()),
    }
    Poll::Pending
}
```

* **Do not write a `poll` if an `async` block with `Notify`, a channel or `poll_fn` will do.** They
  keep the waker for you.
* **Replace the waker on every `Pending`.** `clone_from` skips the work when it is the same one.
* **Check the condition and store the waker under one lock.** Between a check and a later store, the
  event can happen and wake nobody.
* **The same holds for `Notify`.** Create `notified()` first, then check the condition, then wait.
  `notify_waiters` wakes only the futures that exist already. In wasmtime a
  reader of stdin waited for ever until both were put under one lock (b6eef2233).
* **Where several sides wait, wake each of them.** h2 had three wakers for one stream, and a reset woke two
  (30998f2).
* **For each `Pending`, name what will wake it.** Return it only if an inner `poll` in this call
  returned `Pending`, or if you stored the waker. If you stop early with work left, call
  `cx.waker().wake_by_ref()` first.
* **Wait only for what this call needs.** A flush that also waited to read hung for good in sqlx when
  the peer had nothing more to say.
* **Remove the registration in `Drop`**, and when the work ends. Otherwise a map of waiting tasks
  grows with every cancelled one.
* **Test it by moving it**: poll once, move the future into `tokio::spawn`, then cause the event.

Failure-mode check, for each `Poll::Pending` you return: **which line makes sure that this task, and
not the one before, is woken?**

Waking happens after the lock is released: `[R:a-lock-is-hidden-behind-sync-methods]`.

## Every spawned task has an owner that waits for it, and its result is read [R:a-spawned-task-has-an-owner]

> Partly held by lint:clippy::disallowed_methods[R:a-spawned-task-has-an-owner] + type:held::tasks::Tasks where the controls pack is installed; what the program does when a task ends is held by this instruction alone, and without the pack so is the whole rule.

Dropping a `JoinHandle` does not stop the task. It detaches it: the task runs on, and its panic or its
`Err` goes to nobody. A consumer loop that died this way looks exactly like one with nothing to do.

```rust
tokio::spawn(consume(queue));                  // detached: who learns that it ended?

let mut tasks = tokio::task::JoinSet::new();   // owned: dropping the set aborts what is left
tasks.spawn(consume(queue));
while let Some(ended) = tasks.join_next().await {
    ended??;                                   // a panic, then the task's own error
}
```

* **Keep tasks in a `JoinSet`**, a field of the type that started them, so that their life cannot be
  longer than their owner's. For tasks that end on their own by the thousand, a `TaskTracker` from
  `tokio-util` counts them without keeping each result.
* **Read both layers of the result.** The outer `Err` is a panic or an abort, the inner one is yours.
* **Decide what a dead task means.** For a loop that should never end, any return is a failure: stop
  the process, or restart the loop with a delay and a count.
* **Make detaching a named act.** Where nobody needs the outcome, call one function, such as
  `detach(name, future)`, that logs an error or a panic. A bare `tokio::spawn(..);` is then always a
  mistake that a search finds.

Failure-mode check, for each `spawn`: **if this task panics now, which line finds out?**

## A spawned task inherits neither the tracing span nor the task-locals, so pass them on [R:a-spawned-task-loses-its-context]

> Partly held by lint:clippy::await_holding_invalid_type[tracing::span::Entered,tracing::span::EnteredSpan] + type:held::tasks::Tasks::spawn where the controls pack is installed; a thread or blocking closure, which starts with no span is held by this instruction alone, and without the pack so is the whole rule.

```rust
use tracing::Instrument;

let span = tracing::info_span!("send_receipt", %order_id);
tasks.spawn(send_receipt(order_id).instrument(span));
```

Without `.instrument`, the lines are written, and nothing links them to the request. That is noticed
during an incident, when they are needed.

* **Instrument at the spawn.** Use `.in_current_span()` for work that is part of the request, and a
  new span that names the task for work that outlives it.
* **Never hold `span.enter()` across an `.await`.** The guard stays entered while other tasks run on
  the thread, and their lines get this span. Use `.instrument`, or `#[instrument]` on the function.
* **`#[instrument]` records every argument** unless told `skip(..)`. Skip secrets and large values.
* **Pass what the work needs as arguments**: the user, the tenant, the deadline. A task-local is
  invisible in the signature, so its absence is found at run time.
* **Blocking closures and new threads lose both as well.** Enter the span inside the closure, where
  there is no `.await`.

Failure-mode check, for each `spawn`: **from one log line of this task, can the request that caused it
be found?**

## A future written inside a select loop starts again on every turn, so pin what must last outside it [R:a-timer-in-a-select-loop-starts-again]

> Partly held by pack-test:total-time-under-steady-traffic where the controls pack is installed; a select loop without a test of its total time is held by this instruction alone, and without the pack so is the whole rule.

```rust
let limit = tokio::time::sleep(SESSION_LIMIT);
tokio::pin!(limit);
loop {
    tokio::select! {
        message = inbox.recv() => match message { Some(m) => handle(m).await?, None => break },
        () = &mut limit => return Err(SessionError::TooLong),
    }
}
```

`select!` evaluates each branch's expression every time it is reached. A timer inside therefore
measures the time since the last event, and a timer outside measures the time since the start.

* **Both are useful, so say which one it is**: `IDLE_LIMIT` inside, `SESSION_LIMIT` outside. To restart
  a pinned timer on purpose, call `limit.as_mut().reset(deadline)`.
* **The same holds for any future with progress in it.** A request started inside the loop is dropped
  and sent again on each turn. Start it once, outside.
* **A finished future must not be polled again.** Leave the loop, or guard the branch with
  `, if !done`.
* **Branches are tried in random order.** Add `biased;` where one must win, such as shutdown, and put
  it first.
* **While a handler runs, no branch is watched.** `handle(m).await` above delays the limit and
  shutdown for as long as it takes, so a slow handler goes to a task.

Failure-mode check, for each branch of a `select!` in a loop: **should this start again whenever
another branch fires?**

## Flush a tokio file or an async writer before you drop it, and read the result [R:a-tokio-file-is-flushed-before-it-is-dropped]

> Written down from Commits databend 908f0b42; Rocket 67ad831; datafusion d0d93117; cloud-hypervisor 562af12 -- read 2026-12-23.

tokio writes to a file on another thread. `write_all` returns when the last part has been handed over, not
when it has been written.

```rust
let mut f = tokio::fs::File::create(&path).await?;
f.write_all(&data).await?;
f.flush().await?;                 // waits for the last write, and returns its error
```

| tokio 1.55, Windows | without `flush` | with `flush` |
|---|---|---|
| 20 MB, length read at once after the drop | too short in 3 of 100 | 0 of 100 |
| file opened only for reading | `write_all` is `Ok` | `PermissionDenied` |

With files of 100 kB no run was short in 200, so a small test does not show it. The lost error shows every time.

* **Call `flush().await?` after the last write**, on every path that counts as success.
* **For one whole buffer, use `tokio::fs::write`.** It does the write and returns the error. Rocket's repair was
  this.
* **A `tokio::io::BufWriter` that is dropped writes nothing of what it holds.** Three bytes gave a file with 0
  bytes. A destructor cannot wait.
* **`std::io::BufWriter` does write in its `Drop`, and throws the error away.** Call `flush()?` or
  `into_inner()?`.
* **For a pipe or a socket, use `shutdown().await`** when the other side waits for the end.
* **A flush is not a sync.** Data that must survive a power cut also needs `sync_all`
  (`[R:a-file-is-on-disk-before-its-name-points-to-it]`).
* **Test with a full disk or a read-only file**, and assert that the function returns an error.

Failure-mode check, for each writer: **which line would report that the last byte could not be written?**

## An interval makes up missed ticks at once, so choose its missed-tick behaviour [R:an-interval-catches-up-in-a-burst]

> Partly held by lint:clippy::disallowed_methods[tokio::time::interval,tokio::time::interval_at] where the controls pack is installed; many instances that all call on the same second, and a `sleep` used as an interval is held by this instruction alone, and without the pack so is the whole rule.

```rust
let mut every = tokio::time::interval(POLL_EVERY);
every.set_missed_tick_behavior(MissedTickBehavior::Delay);
loop {
    every.tick().await;
    poll().await;
}
```

The default is `Burst`: the interval owes one tick per period, and pays its debt immediately. That is
right for counting periods, and wrong for calling anyone.

* **`Delay`** waits a whole period after a late tick. Use it for polling and for retries.
* **`Skip`** drops the missed ticks and keeps the original rhythm. Use it for work that belongs to
  the clock, such as one sample on each second.
* **`Burst`** is a choice as well, so write it down where it is meant.
* **The first tick is immediate.** Call `tick()` once before the loop, or use `interval_at`, if the
  first turn should come after a period.
* **A `sleep` at the end of the loop is not an interval**: its period is the delay plus the work.
* **Spread many instances out** with a random first delay, or all of them call on the same second.

Failure-mode check, for each interval: **after ten missed periods, what does the next second look
like to whoever is called?**

## A test of timeouts and retries pauses the clock, and never sleeps for real [R:async-tests-run-on-paused-time]

> Partly held by pack-detector:ast-grep[real-sleep-in-a-test] where the controls pack is installed; a real sleep in a test helper, and a race that one thread cannot show is held by this instruction alone, and without the pack so is the whole rule.

```rust
#[tokio::test(start_paused = true)]
async fn gives_up_after_the_limit() {
    let started = tokio::time::Instant::now();
    let answer = lookup(&Silent).await;
    assert!(matches!(answer, Err(LookupError::TooSlow { .. })));
    assert_eq!(started.elapsed(), LOOKUP_LIMIT);
}
```

With the clock paused, time stands still while any task can run, and jumps to the next timer when all
are waiting. The test is exact and takes no time. It needs tokio's `test-util` feature, for tests only.

* **Use `tokio::time::Instant`** in the code under test. `std::time::Instant` is not paused.
* **Never wait for "long enough".** Wait for the event itself: a `oneshot`, a `Notify`, a joined
  handle. A `sleep` in a test is a guess about someone else's machine.
* **Do not pause the clock around real I/O.** While a socket is waited for, the runtime looks idle,
  so time jumps and the timeout fires. Use `tokio::io::duplex` or `tokio_test::io::Builder` instead.
* **`#[tokio::test]` runs on one thread.** Races between threads do not appear there. Use
  `flavor = "multi_thread"` for them, and `loom` for code that has its own atomics.
* **Test the cancelled path as well**: poll the future once, drop it, and check what is left
  (`[R:a-dropped-future-stops-at-its-await]`).

Failure-mode check, for each test with a duration in it: **would it still pass on a machine ten times
slower?**

## A timeout or an abort acts only at an await, so blocking work needs its own way to stop [R:blocking-work-cannot-be-cancelled]

> Partly held by lint:clippy::disallowed_methods[R:blocking-work-cannot-be-cancelled] + type:held::blocking::Blocking::run where the controls pack is installed; a closure that never looks at its stop signal is held by this instruction alone, and without the pack so is the whole rule.

The runtime regains control only when a future returns `Pending`. Until then it cannot check a timer,
switch task or stop this one.

* **`timeout` over code with no `.await` never fires.** It even reports success, late.
* **`spawn_blocking` moves the wait and does not make it stoppable.** Once the closure has started,
  `abort` has no effect, and a `timeout` around the handle abandons the closure without ending it. It
  keeps its thread, and the runtime waits for it at shutdown unless `shutdown_timeout` is used.
* **Give the closure a way to stop**: a `CancellationToken` or an `AtomicBool` that it checks in its
  loop, and a time limit of the blocking call's own, such as a socket or a busy timeout.
* **Limit how many run.** The blocking pool allows 512 threads, which suits waiting and not
  computing. Put a `Semaphore` of about the number of cores before computation, or use a pool made
  for it, such as `rayon`, and send the result back on a `oneshot`.
* **`join!` does not make computation parallel.** Its branches share one task: two busy branches of
  50 ms took 100. Only separate tasks can run on separate threads.
* **Split a long loop** with `tokio::task::yield_now().await` every few hundred microseconds, if it
  must stay in async code.

What may block at all inside async code is `[R:async-all-the-way]`.

Failure-mode check, for each computation and `spawn_blocking`: **what makes this stop early, and how
long after it is asked to?**

## Every wait on something outside the process has a deadline, set where the request begins [R:every-outside-wait-has-a-deadline]

> Partly held by lint:clippy::disallowed_methods[R:every-outside-wait-has-a-deadline] + type:held::wait::Timed where the controls pack is installed; limits that add up, and a client library that the ban does not list is held by this instruction alone, and without the pack so is the whole rule.

Tokio adds no deadline of its own. A peer that disappears without closing the connection leaves a read
waiting until something else ends it, and nothing else may exist.

```rust
let answer = tokio::time::timeout(LOOKUP_LIMIT, client.lookup(id))
    .await
    .map_err(|_| LookupError::TooSlow { limit: LOOKUP_LIMIT })??;
```

* **Put the limit in the client's constructor**, so that every call has one, and a caller that needs
  another says so. Check what the client's own default is: for many it is none.
* **Pass a deadline, not a duration, through nested calls.** Three calls with ten seconds each are
  thirty. Take an `Instant` where the request begins, and use `timeout_at`.
* **Make the wait for a permit, a pooled connection or a lock part of the limit.** Under load that is
  where the time goes.
* **A timeout is an answer of its own**: a variant that carries the limit
  (`[R:errors-name-what-failed]`). It does not say that the other side did nothing, so a change that
  timed out is asked about or repeated safely, never assumed to have failed.
* **Retry with a growing, random delay and a limit on attempts**, and only what is safe to repeat.
* **A timeout works only at an `.await`** (`[R:blocking-work-cannot-be-cancelled]`).

Failure-mode check, for each call that leaves the process: **if no answer ever comes, which line gives
up, and after how long?**

## Shutdown is a request that every task hears and a wait for them to finish, with a limit [R:shutdown-waits-for-what-was-started]

> Partly held by lint:clippy::disallowed_methods[tokio::signal::ctrl_c] + pack-test:held::tasks::Tasks::finish where the controls pack is installed; a return from `main` that skips the wait is held by this instruction alone, and without the pack so is the whole rule.

When the runtime is dropped, every task is dropped at its next `.await`. The buffer is not flushed and
the message is not acknowledged. The process still exits with 0.

```rust
let stop = CancellationToken::new();
let work = TaskTracker::new();
work.spawn(consume_until(queue, stop.child_token()));

stop_requested().await;              // SIGTERM or Ctrl-C
stop.cancel();
work.close();
if tokio::time::timeout(GRACE, work.wait()).await.is_err() {
    tracing::error!(left = work.len(), "stopped before all work had finished");
}
```

* **Three steps, in this order**: stop accepting, tell everyone, wait. The wait has a limit shorter
  than the one of whoever sends the kill (10 seconds for Docker, 30 for Kubernetes, 90 for systemd,
  unless set).
* **Each loop has a branch for `stop.cancelled()`** where it is safe to stop: between two messages
  and not within one.
* **Listen for SIGTERM on Unix** as well as Ctrl-C. A service manager sends the first.
* **Give each task a child token**, as above, so that a part can be stopped alone, and stopping the whole stops
  the parts.
* **Make the wait visible.** Log what was still running at the limit.
* **Still survive `kill -9`.** A graceful stop saves time. It is not what makes data safe.

An HTTP server's half of this is `[R:a-server-finishes-what-it-accepted]`.

Failure-mode check: **if SIGTERM arrives while this line runs, what is lost?**

## Types are checked by tsc in the gate, in strict mode; the bundler only strips them [R:a-bundler-strips-types-it-never-checks]

> Partly held by compiler:TS2322 + compiler:TS18047 + compiler:TS2532 where the controls pack is installed; whether the gate runs `tsc`, and a hand-written declaration file is held by this instruction alone, and without the pack so is the whole rule.

TypeScript's types exist only for the checker. The tools that turn `.ts` into running
JavaScript — esbuild, swc, Vite, Bun, `tsx`, Node's own type stripping — remove the
annotations and emit what is left. They do not check. A program full of type errors builds,
bundles and runs.

* **`tsc --noEmit` runs in the gate**, over the whole project, and fails the build —
  alongside the bundler, not instead of it. An editor's diagnostics are advice to whoever has
  the file open.
* **`"strict": true`, plus two flags that it does not include**: `noUncheckedIndexedAccess`
  (an array element or record lookup is `T | undefined`, which is what it is at runtime) and
  `exactOptionalPropertyTypes` (an optional property may be absent, not set to `undefined`:
  `[R:an-optional-property-says-if-undefined-fits]`).
  Without `strictNullChecks` every type silently includes `null` and `undefined`, and most of
  the other rules in this set hold nothing.
* **Write `strict` down.** It is on by default since TypeScript 6 and was off in 5, so without it the same
  file is checked in one place and not in the other.
* **Keep TypeScript 6 beside 7 for the type-aware lints.** typescript-eslint 8.76 and 8.77 stop with an
  error on TypeScript 7. Oxlint with `--type-aware` runs without it.
* **Suppressions are counted.** `// @ts-ignore` silences whatever error is on the next line,
  including one introduced later; `// @ts-expect-error` fails once the error it expects is
  gone, so it cannot outlive its reason. Use the second, with the reason beside it, and lint
  the first away (`@typescript-eslint/ban-ts-comment`).
* **`skipLibCheck` skips every declaration file**, your own included. Keep hand-written
  types in `.ts` source, where they are checked.

This is `[R:guarantee-needs-a-reader]` for a language whose reader is optional by design;
`[R:a-type-hint-is-checked-or-it-is-a-comment]` is the same rule in Python.

Failure-mode check: **if I introduce a type error now, which command in the gate fails?**

## Ship every type that your declaration files name [R:a-declaration-depends-on-what-it-names]

> Written down from Commits socket.io 07cbe151; vite 57916a476; material-ui 135d00a409; polaris ef4d6da91; vue core 11c2ad4a; hono eb9c1126; nest 40adeb15f; solid fb4e637a; TanStack query be3746f06 -- read 2026-12-23.

A declaration file is code for the user's compiler. What it imports must be installed on the user's machine.

```ts
// node_modules/lib-dep/dist/index.d.ts, where nothing installs the types of "ws"
import type { Socket } from "ws";
export declare function connect(): Socket;

connect().anything.at.all;      // in the user's code
```

With `skipLibCheck: false` this gave `TS2307: Cannot find module 'ws'`. With `skipLibCheck: true` it
compiled without a word, because `Socket` had become `any`. This ran with TypeScript 7.1.2.

* **Put `@types/x` in `dependencies`** when a declaration names a type of `x`. It is not a development tool.
* **Make it an optional peer dependency** when the user should choose the version, as vite does for
  `@types/node`.
* **Or do not name it.** hono wrote the few members out, so that its types need no DOM library.
* **Look for what you did not write**: a `/// <reference types>` that the compiler added, and re-exports of a
  file that `stripInternal` emptied.
* **Test the package from outside.** Run `npm pack`, install the file in an empty project, and run `tsc` with
  `skipLibCheck: false`. Inside your own repository every development package is there.

Failure-mode check: **for each import in the published `.d.ts` files, which entry of `package.json` installs
it for the user?**

The same test for the code is `[R:test-the-javascript-you-ship]`.

## States are a discriminated union, and every switch over one ends in a never check [R:a-discriminated-union-ends-in-never]

> Partly held by lint:@typescript-eslint/switch-exhaustiveness-check + lint:relearn/state-as-flags + type:TS2345 where the controls pack is installed; a chain of `if` with no last arm, and flags whose names the lint does not know is held by this instruction alone, and without the pack so is the whole rule.

```ts
type Fetch<T> =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; error: FetchError }
  | { kind: "loaded"; data: T };

function render(s: Fetch<User>): string {
  switch (s.kind) {
    case "idle": return "";
    case "loading": return "…";
    case "failed": return s.error.message;
    case "loaded": return s.data.name;
    default: return assertNever(s);
  }
}

function assertNever(x: never): never {
  throw new Error(`unhandled variant: ${JSON.stringify(x)}`);
}
```

Each variant carries exactly the fields that exist in that state, so `data` cannot be read
while loading — the checker narrows on `kind` and refuses it. That is
`[R:make-illegal-states-unrepresentable]` in the language where it costs least. The shape it
replaces, `{ success: boolean; data?: T; error?: string }`, has eight combinations and two
meanings, and every reader must remember which.

* **The `default` arm calls `assertNever`.** When every variant is handled, `s` has narrowed to
  `never` and the call compiles. Add a variant and every switch that forgot it is a compile
  error naming the function — the guarantee of Rust's `match`, Java's sealed switch
  (`[R:seal-the-alternatives]`) and Python's `assert_never` (`[R:a-match-ends-in-assert-never]`).
  `@typescript-eslint/switch-exhaustiveness-check` reports the same as a lint.
* **A union of string literals, not an `enum`**, for a closed set of names:
  `type Mode = "read" | "write"` is erased at runtime and narrows the same way. A value of type
  `number` is assignable to a numeric `enum`, which then holds a member that does not exist.
* **No bare boolean for a named state**: `save(true)` is a guess at the call site;
  `save({ overwrite: "yes" })` or a two-member union is not, and a third option later is an
  addition rather than a redesign.

Failure-mode check: **if a variant is added tomorrow, which functions stop compiling — and is
that every one that branches on it?**

## Data from outside the program is unknown until a schema parses it, and the type is derived from the schema [R:a-response-is-unknown-until-parsed]

> Partly held by lint:no-restricted-syntax + lint:no-restricted-properties + lint:relearn/claimed-type where the controls pack is installed; a package that declares a type it does not check, and a schema that is wrong is held by this instruction alone, and without the pack so is the whole rule.

`JSON.parse` returns `any`, and so do `response.json()` and most drivers. Assigning the result
to a typed variable is an assertion with the syntax of a declaration: the checker accepts it,
and nothing checks the data.

`[R:parse-dont-validate]` at this boundary means a schema, run once, that produces the typed
value or refuses:

```ts
const User = z.object({ id: z.string(), name: z.string(), age: z.number().int() });
type User = z.infer<typeof User>;

const user = User.parse(await res.json());   // throws, naming the field, if the shape is wrong
```

* **Derive the type from the schema; never write both.** A hand-written `interface User`
  beside a separate validator is two copies of one fact (`[R:one-home-per-rule]`), and the
  first field added to one and not the other is accepted by the checker and missed at runtime.
  zod, valibot and ArkType all infer the type from the schema; choose one per codebase and
  price it (`[R:price-every-dependency]`).
* **What crosses in is `unknown`**: `JSON.parse(s) as unknown`, then parse. The
  `no-unsafe-assignment` lint catches the `any` before it is annotated away.
* **The environment is a boundary too.** An environment variable is `string | undefined`. Parse
  the configuration once at startup into a typed object and fail with a message naming the
  variable, rather than reading the environment across the codebase.
* **Parse into domain types, not only the wire shape** — brands, ranges and unions are applied
  here (`[R:brand-a-domain-identifier]`), so the interior never checks again.

Failure-mode check, for every value that entered from outside: **what ran on the data itself
before the program trusted its type?**

## Decide whether a type goes over a union member by member [R:a-type-over-a-union-says-if-it-distributes]

> Written down from Commits TanStack query f6d92a7a7, router a9d23a46f; vue core 0695c69e; angular e441ff44b4 -- read 2026-12-23.

`Omit` sees the union as one object and keeps only the common properties. A conditional type on a bare
parameter does the opposite: it runs once for each member.

```ts
type Result =
  | { status: "ok"; id: string; data: number }
  | { status: "failed"; id: string; error: string };

type Plain = Omit<Result, "id">;                    // { status: "ok" | "failed" }: data is gone

type DistributiveOmit<T, K extends PropertyKey> = T extends unknown ? Omit<T, K> : never;
type Kept = DistributiveOmit<Result, "id">;         // still two members, still narrows

type Each<T>  = T extends string ? { text: T } : { value: T };       // a union of boxes
type Whole<T> = [T] extends [string] ? { text: T } : { value: T };   // one box of a union
```

* **Use a distributive form for a union with a tag.** `Pick`, `Omit` and `interface X extends Omit<...>` all
  flatten it. A mapped type over `keyof T`, such as `Partial`, keeps the members.
* **Put both sides in square brackets when the union belongs to the value**, as in
  `FormControl<string | number>`.
* **Expect `never` from `never`.** A distributive type has no member to run on, so `Each<never>` is `never`.
* **Write a type test with a union in it.** With a single type both forms look right.

Failure-mode check: **what does this type give for `A | B`, and is that what the value is?**

A tagged union is worth keeping for `[R:a-discriminated-union-ends-in-never]`.

## Write `?: T | undefined` in a public type when undefined is allowed [R:an-optional-property-says-if-undefined-fits]

> Written down from Commits radix-ui primitives 4a49a343; react-router fc85db63; floating-ui 73c1f762; better-auth 2f6ca3f37; typescript-eslint 716b7833e; TanStack query 6c067817d; redux-toolkit ff237714 -- read 2026-12-23.

`timeout?: number` says that the property may be missing. Whether it may also be there with the value
`undefined` depends on a flag of the **caller's** project.

```ts
interface Options { timeout?: number; label?: string | undefined }
declare const given: number | undefined;

start({ label: undefined });    // compiles everywhere
start({ timeout: given });      // error TS2379 for a caller with exactOptionalPropertyTypes

({ ...{ timeout: 30 }, ...{ timeout: undefined } }).timeout        // undefined, not 30
```

* **In a type that others import, write `?: T | undefined`** wherever `undefined` means the same as missing.
  Without the flag the two forms are equal, so nobody loses anything.
* **Write `?: T` only when the two differ**, as in a patch, where missing means "leave it" and a value of
  `undefined` would mean "clear it".
* **Turn the flag on in the library itself.** Only then does its own gate see what those callers see.
* **Fill defaults by destructuring**: `const { timeout = 30 } = options` gave 30 for missing and for
  `undefined`. A spread of the options over the defaults did not.
* **To pass a value on, leave the property out**: `...(n !== undefined && { timeout: n })` compiles under the
  flag.

Failure-mode check: **what happens when a caller passes this property with the value `undefined`, in the types
and at run time?**

The flag itself is in `[R:a-bundler-strips-types-it-never-checks]`.

## `any`, `as` and `!` switch the checker off where they appear: use unknown and narrow [R:any-as-and-bang-switch-the-checker-off]

> Partly held by lint:@typescript-eslint/no-explicit-any + lint:@typescript-eslint/no-unsafe-type-assertion + lint:@typescript-eslint/no-non-null-assertion where the controls pack is installed; whether the reason beside a disabled lint is true is held by this instruction alone, and without the pack so is the whole rule.

Each of the three is the programmer telling the checker to stop:

* **`any`** opts a value out of checking, and everything derived from it: `x.foo.bar()` on an
  `any` is an `any`, unchecked. It spreads without a trace — a function returning `any` makes
  every caller's variable `any`. Use **`unknown`** for a value whose type is not yet known; it
  accepts anything and allows nothing until narrowed by `typeof`, `in`, a class check, a
  type guard or a schema parse.
* **`as T`** is not a conversion and not a check. It compiles to nothing; the value is
  whatever it was. `JSON.parse(s) as Config` is a claim about a string nobody has looked at
  (`[R:a-response-is-unknown-until-parsed]`). Where the checker should confirm that a value
  fits a type without widening it, use `satisfies` (4.9+), which checks and keeps the precise
  type.
* **`x!`** asserts non-null. When it is wrong, the program reads a property of `undefined` at
  that line or later. Narrow instead: an early return, `??` with a real default, or a thrown
  error naming what was missing.

`as const` is not in this list: it narrows rather than asserts, and it is checked.

The type-aware lints hold this mechanically: `@typescript-eslint/no-explicit-any`; the
`no-unsafe-assignment`, `no-unsafe-member-access`, `no-unsafe-call` and `no-unsafe-return`
family, which follows an `any` that arrived from a library; `no-non-null-assertion`; and
`consistent-type-assertions` with `assertionStyle: "never"` where a codebase can afford it.

Failure-mode check, for every assertion: **what verified this claim, and what happens at
runtime when it is false?**

## A domain identifier is a branded type with one constructor, because structural typing treats an alias as the same type [R:brand-a-domain-identifier]

> Partly held by lint:relearn/primitive-alias + lint:relearn/mixed-brands + type:TS2345 where the controls pack is installed; two parameters typed plainly `string`, which a caller can swap is held by this instruction alone, and without the pack so is the whole rule.

`[R:newtype-liberally]` does not survive structural typing as written. A type alias is another
name for the same type: `type UserId = string` accepts every string, and a function taking
`(user: UserId, order: OrderId)` accepts its arguments in either order.

The newtype here is a **brand**: an intersection with a property no ordinary value has. It is
erased at runtime, so it costs nothing — unlike Java's wrapper
(`[R:a-wrapper-type-is-not-free-here]`).

```ts
declare const brand: unique symbol;
type Brand<T, B extends string> = T & { readonly [brand]: B };

export type UserId = Brand<string, "UserId">;
export function UserId(s: string): UserId {
  if (!/^u_[a-z0-9]{12}$/.test(s)) throw new TypeError(`not a user id: ${s}`);
  return s as UserId;   // the one assertion, inside the one constructor
}
```

* **The constructor holds the only `as`.** Everywhere else a `UserId` is obtained by calling
  it — `[R:parse-dont-validate]`, with the brand as the witness that the check ran. A module
  exporting the type and its constructor and nothing else is as close as TypeScript comes to a
  private field (`[R:private-fields-only]`).
* **Brand units as well as identifiers**: `Cents`, `Millis`, `Bytes`. A `number` meaning three
  different things is three types.
* **Apply brands where data is parsed** (`[R:a-response-is-unknown-until-parsed]`); schema
  libraries support it, so the brand is attached at the same point the data is checked.
* **A brand is a compile-time fact only.** At runtime the value is a plain string, so a brand
  never replaces checking data from outside, and a JSON round trip loses it.

Failure-mode check, for every primitive in a signature: **if a caller swaps two of these
arguments, does it still compile?**

## Name the types in every entry of `exports` [R:each-export-names-its-types]

> Written down from Commits jose 5a6d8f0; effect 713e29a37; hono 26084dbd; svelte eaa9ffa33; angular da056a1fe2; sequelize 23a0cb45; socket.io 605de78d; deno d1cdf65b1, a way round for such packages -- read 2026-12-23.

Once `package.json` has `exports`, a modern resolver no longer reads the `types` field at the top.

```json
{ "types": "./dist/index.d.ts",
  "exports": { ".": { "import": "./dist/esm.js" } } }
```

Under `nodenext` the import gave `TS7016: Could not find a declaration file`, and the compiler added that
there are types which it could not reach through `exports`. The old resolver found them.

* **Put `types` into each entry, and put it first.** Conditions are tried in order. TypeScript 5.9 and 7.1
  still found it when it stood last in my test, but Deno needed a special case for such packages.
* **Do it for every sub-path**, patterns such as `"./locales/*"` too.
* **Write the extension inside declaration files.** With `export * from "./thing"` in the `.d.ts` the name was
  missing under `nodenext` (`TS2305`), and `skipLibCheck` hid the reason. Under `bundler` it worked.
* **Give each format its own declarations** when you ship both: `import` with `.d.mts`, `require` with
  `.d.cts`. One ES module declaration for both gave `TS1471` on `require` under `node16`.
* **Check the packed file**: `npx @arethetypeswrong/cli --pack .` reported this package as "No types" for
  `node16` and `bundler`, and as fine for `node10`.

Failure-mode check: **does each entry of `exports` resolve to types under `nodenext` and under `bundler`?**

What Node itself loads is `[R:test-the-javascript-you-ship]`.

## Tests and type checks run against the module resolution and the output that production runs [R:test-the-javascript-you-ship]

> Partly held by compiler:TS2307 + pack-detector:import-not-found + pack-detector:does-not-load where the controls pack is installed; a path that only runs after start-up, and an entry that is not the main one is held by this instruction alone, and without the pack so is the whole rule.

`[R:verify-through-production-path]`: in a TypeScript project the production path is the
emitted JavaScript, loaded by the runtime's module resolver, with dependencies installed from
the lockfile. The test runner usually runs none of that: it transforms each file on the fly,
resolves imports with its own resolver and configuration, and — like every transformer — does
not type-check (`[R:a-bundler-strips-types-it-never-checks]`).

The breaks this lets through are configuration:

* **Path aliases** (`"paths"` in `tsconfig.json`) are a checker feature. `tsc` does not rewrite
  them in its output and Node does not read `tsconfig.json`, so `import "@/db"` works in the
  editor and in tests and fails under `node dist/main.js` unless the build or the
  `package.json` `imports` field provides it.
* **ESM resolution needs the extension.** Under `"module": "nodenext"` a relative import is
  written with `.js`, even in a `.ts` file; leaving it off type-checks under a looser
  `moduleResolution` and fails at runtime.
* **ESM and CommonJS interop** — a default import of a CommonJS package, `require` of an
  ESM-only one — behaves differently under a transformer's helpers and under Node.

So:

* **One `moduleResolution` for every tool**: `nodenext` for code Node runs, `bundler` only when a
  bundler produces what ships, and the test runner reads the same configuration.
* **A smoke test runs the built artefact.** Build exactly as the release does, start it, and
  exercise one real path. A library is packed (`npm pack`) and imported from a scratch project,
  which is how its users will meet it.
* **`tsc --noEmit` is its own stage**, because the test run proves nothing about types.

Failure-mode check: **which file and which resolver does production load — and did any test go
through them?**

## Keep an I/O buffer alive until its completion arrives, not until you lose interest [R:a-buffer-belongs-to-the-kernel-until-it-completes]

> Written down from Commits glommio 6466125; compio b5d3119; tokio-uring 4b0e07e; folly 47ba70b79, diffs read -- read 2026-12-23.

With `read`, the kernel has finished with the buffer when the call returns. With io_uring it finishes when the
completion arrives. Dropping a future or passing a timeout tells the kernel nothing.

```text
a read of a pipe is submitted, and then somebody writes to the pipe:
buffer freed, the same address given to a new owner     the new owner reads "written by the kernel"
ring closed, its memory still mapped                    buffer changed in 2000 of 2000 runs
ring closed and unmapped                                buffer changed in    0 of 2000 runs
cancelled, and both completions seen                    buffer unchanged
```

* **Give the buffer to the operation, and take it back from the completion.** So `read(buf).await` returns the
  buffer: `(result, buf)`. A safe function that takes a `&mut [u8]` cannot promise this.
* **`SEND_ZC` completes twice, and the buffer is yours after the second.** The first completion has `F_MORE`,
  the second `F_NOTIF`. A buffer filled again after the first changed 174080 of the 178176 bytes that arrived.
* **When a future is dropped, move its buffer to the driver.** The driver frees it when the completion comes.
* **A cancel is a request.** It has its own completion. Wait for that of the read as well: `-ECANCELED`, or a
  normal result.
* **At shutdown, cancel all and wait for all**, before you free anything.
* **Closing the ring is not enough.** A mapping keeps it alive, as the table shows. Reads from a disk were not
  tested.
* **The same holds for the address, the `iovec` and the `msghdr`** that the operation points to.
* **Miri does not see the kernel's writes.** Test by dropping the future and then letting the data arrive.

Failure-mode check: **if this future is dropped now, who owns the buffer until the kernel is done?**

What a dropped future leaves undone in general is `[R:a-dropped-future-stops-at-its-await]`.

## Read a structure out of bytes with read_unaligned or a checked cast [R:a-byte-buffer-has-the-alignment-of-a-byte]

> Written down from Commits nix f4fc06d, 0a99945; rustix af0af27; arrow-rs 3a2c3568; winit 2b1c8cea; aya 5f0ff169; qdrant 95ce71103, diffs read; nix 15ed5a5 and memchr 4ee2398, messages read -- read 2026-12-23.

A `[u8]` promises alignment 1. The address is often a multiple of 8 by luck, since the allocator gave it, and
then all tests pass. winit crashed only on a Raspberry Pi.

```rust
#[repr(C)] #[derive(Clone, Copy)] struct Rec { len: u32, id: u32 }

let r = unsafe { &*b.as_ptr().cast::<Rec>() };                    // wrong
let r = unsafe { b.as_ptr().cast::<Rec>().read() };               // wrong too

assert!(b.len() >= size_of::<Rec>());
let r = unsafe { b.as_ptr().cast::<Rec>().read_unaligned() };     // right
```

```text
b begins at an odd address:   debug build                               release build    Miri
&*                            panics: misaligned pointer dereference    passes           Undefined Behavior
read()                        passes                                    passes           Undefined Behavior
read_unaligned()              passes                                    passes           passes
```

* **Copy the value out with `read_unaligned`**, after a test of the length.
* **Only for a type that every pattern of bytes fits.** A `bool`, an `enum` or a `char` in it is Undefined
  Behavior when the byte is wrong: Miri refused a `bool` read from a 2. Use `TryFromBytes` of `zerocopy`.
* **Let `zerocopy` or `bytemuck` do it** without `unsafe`. `Rec::read_from_bytes(b)` copies, and wants exactly
  the size of `Rec`. For a longer buffer take `read_from_prefix`.
  `Rec::ref_from_bytes(b)` borrows, and here it returned an error.
* **When the callee needs an aligned buffer, make one**: a `Vec<u64>`, or a wrapper with `#[repr(align(8))]`.
* **Turn on `clippy::cast_ptr_alignment`.** It is off by default, and it marked both wrong lines above.
* **Do not trust the debug check alone.** It saw the reference and not the `read()`. Run Miri.
* **Test at an odd address.** Put the bytes at offset 1 of an aligned array, so that luck cannot help.
* **For numbers use `u32::from_le_bytes`.** It needs no alignment, and it states the byte order.

Failure-mode check: **what in the type of this buffer says that its address is a multiple of 4?**

The other promises of a reference are `[R:a-reference-promises-more-than-a-pointer]`.

## Keep the owner of a string or buffer in a variable for as long as foreign code uses its pointer [R:a-c-string-outlives-its-pointer]

> Partly held by lint:clippy::disallowed_methods[R:a-c-string-outlives-its-pointer] + type:held_ffi::call::with_c_str + compiler:rustc::dangling_pointers_from_temporaries where the controls pack is installed; a C function that keeps the pointer after the call is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits git2-rs 262be4b, c01c276; rust-openssl ca248739, cc268677 -- read 2026-12-23, for what was added that day; the lint run with rustc 1.100.1.

```rust
let name = CString::new(name).map_err(|_| OpenError::NulInName)?;   // lives until the end of the scope
// SAFETY: `name` ends in a NUL and outlives the call, which does not keep the pointer.
let handle = unsafe { open_device(name.as_ptr()) };
```

* **The pointer lives to the end of the statement.** Used as an argument in that same statement it is valid.
  Stored with `let p = CString::new(t)?.as_ptr();` it dangles, and rustc says so
  (`dangling_pointers_from_temporaries`).
* **"No text" may come back as null.** `CStr::from_ptr(null())` is undefined behaviour, so the wrapper returns
  `Option`. git2-rs and rust-openssl each had to add the test.
* **A pointer keeps nothing alive.** The same holds for `Vec::as_ptr` and `Box`. A vector that grows also
  moves, which leaves earlier pointers dangling.
* **A `&str` has no NUL at its end.** Use `CString`, or a literal: `c"text"`.
* **A NUL inside the text cuts it short on the other side.** `CString::new` refuses it. For Windows
  strings check it yourself: a path checked as `ok.txt\0.exe` is not the path that is opened.
* **Windows takes UTF-16 with a NUL.** Use `OsStr::encode_wide().chain([0])`, not `str::encode_utf16`,
  for paths, since a path may hold what a `str` cannot. Call the `W` functions and not the `A` ones.
* **Text that arrives may be invalid.** Use `CStr::from_ptr(p).to_str()` and handle the error.
* **Read whether the function keeps the pointer.** If it does, the owner has to live as long, in a field
  beside the handle.
* **Who allocates also frees.** Return C's memory to C's `free`, and `CString::into_raw` to
  `CString::from_raw`.

Failure-mode check, for each `.as_ptr()`: **which variable owns this memory, and on which line does it
end?**

## Leave a value valid before each call into code you did not write, because that code can panic [R:a-callers-code-can-panic-half-way]

> Partly held by pack-test:held_ffi::testing::panic_everywhere where the controls pack is installed; a panic in a caller's drop, eq, hash or closure, and any container that no such test covers is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits hashbrown 1fa1dcc; rust-smallvec 04093b5, 1f40252, 26b2490; tokio a82bdeeb, 82e70af0; rayon 9bb8a6d; imbl-sized-chunks c438e1d1 -- read 2026-12-23. The two functions below were run under Miri, nightly 1.103.0 of 2026-12-18.

`T: Clone` lets the caller put any code in the middle of yours. If it panics, your destructor runs at
once, and it believes whatever `len` says at that moment.

```rust
unsafe { v.set_len(src.len()) };                    // a promise not yet kept
for (i, e) in src.iter().enumerate() {
    unsafe { p.add(i).write(e.clone()) };           // panics at the second element
}

for (i, e) in src.iter().enumerate() {
    let e = e.clone();                              // the caller's code runs first
    unsafe { v.as_mut_ptr().add(i).write(e) };
    unsafe { v.set_len(i + 1) };                    // true at every moment
}
```

```text
first form:   error: Undefined Behavior: reading memory at alloc40668[0x8..0x10], but memory is uninitialized
second form:  test clone_panics_guarded ... ok
```

* **List the calls that run the caller's code**: `clone`, `drop`, `eq`, `hash`, `cmp`, `next`, a closure, a
  `Waker`. `reserve` can panic as well, and smallvec had to repair that case.
* **Finish the change on your side first, or do not start it.** Make the call, then change the state.
* **Raise the length after each write, and lower it before you move elements out.** A leak after a panic
  is safe. A second drop is not.
* **Where the state must be wrong for a while, put the repair in a guard with a `Drop`.** The destructor
  runs on both ways out. tokio and rayon use one.
* **Test with a type that panics on the n-th call, for every n, under Miri.** The guard in hashbrown was
  wrong for the first element only.

Failure-mode check, for each call to a generic method or a closure: **if this line panics, what does the
destructor find?**

Lock state after a panic outside unsafe code is a question for the lock. Running Miri is
`[R:unsafe-code-runs-under-miri]`.

## A type shared with foreign code states its layout, and accepts every value the other side can send [R:a-foreign-type-states-its-layout]

> Partly held by compiler:rustc::improper_ctypes + compiler:const-assertion[size_of,offset_of] + pack-detector:ast-grep[bool-from-c] where the controls pack is installed; a Rust enum that receives a number it does not list is held by this instruction alone, and without the pack so is the whole rule.

```rust
#[repr(C)]
pub struct RawReply { kind: u32, length: u32 }          // plain numbers: any bits are valid

impl Reply { fn from_raw(raw: RawReply) -> Result<Self, UnknownKind> { Kind::known(raw.kind).map(Self) } }
```

* **`#[repr(C)]` on every struct that crosses**, and `#[repr(transparent)]` on a newtype around one
  field.
* **Receive numbers and make enums afterwards.** A Rust `enum` or `bool` with a value it does not list is
  undefined behaviour before any `match` runs. This is `[R:parse-dont-validate]` at the last edge there
  is.
* **Check the size at compile time**: `const _: () = assert!(size_of::<RawReply>() == 8);`, against the
  number from the C side.
* **Use `c_int`, `c_long` and `c_char`** where the header does. `c_long` has 32 bits on 64-bit Windows and
  64 on Linux, and `c_char` is signed on some machines and not on others.
* **Generate the declarations** with `bindgen`, or take them from `windows-sys` or `libc`. A wrong
  hand-written signature links without complaint.
* **Fill in the size field.** Many Windows structures begin with `cbSize`, and the call fails without it.
* **`Option<extern "C" fn()>` is the nullable function pointer.** A plain one may never be null.

Failure-mode check, for each field that arrives from outside: **which bit pattern would be invalid here,
and who rules it out?**

## A handle from the operating system is owned by a type that closes it once, and knows which value means failure [R:a-handle-closes-itself]

> Partly held by lint:clippy::disallowed_methods[R:a-handle-closes-itself] + type:OwnedFd + type:OwnedHandle where the controls pack is installed; the failure value to test for before a handle is wrapped is held by this instruction alone, and without the pack so is the whole rule.

```rust
// SAFETY: `path` ends in a NUL and outlives the call. The other pointers may be null.
let raw = unsafe { CreateFileW(path.as_ptr(), GENERIC_READ, 0, null(), OPEN_EXISTING, 0, null_mut()) };
if raw == INVALID_HANDLE_VALUE { return Err(io::Error::last_os_error()); }
// SAFETY: `raw` was just returned to us, is valid, and nobody else owns it.
let file = unsafe { OwnedHandle::from_raw_handle(raw) };
```

* **Wrap it on the next line**, in `OwnedHandle` on Windows or `OwnedFd` on Unix. Every `?` after that
  closes it.
* **Read what failure looks like, for each function.** `CreateFileW` returns -1, `OpenProcess` and
  `CreateEventW` return null. The wrong test passes a failure on as a handle.
* **-1 is also a valid pseudo-handle**: the current process. A failed open passed on without a check can
  therefore act on your own process.
* **Match the closing call**: `CloseHandle`, `FindClose`, `RegCloseKey`, `CloseServiceHandle` and
  `closesocket` are different. Make a type for each, with a `Drop` that calls its own.
* **Never close what you only borrowed.** `BorrowedHandle<'_>` in a signature says so. A handle closed
  twice may by then belong to someone else.
* **Neither `Copy` nor `Clone`** for an owner. Duplicate with `try_clone`.
* **Do not let children inherit it**, unless that is the purpose.

Failure-mode check, for each raw handle: **what closes this if the next line returns early, and what
does its failure value look like?**

## Read the operating system's last error on the line after the call that failed [R:a-last-error-is-read-at-once]

> Partly held by pack-detector:ast-grep[last-error-by-hand] + type:held_ffi::os_call where the controls pack is installed; which return value means failure for the function called is held by this instruction alone, and without the pack so is the whole rule.

```rust
// SAFETY: `handle` is open and owned by us.
if unsafe { FlushFileBuffers(handle) } == 0 {
    return Err(io::Error::last_os_error());   // nothing between the call and this
}
```

The last error is one number for each thread, and any call may write to it, successful or not.
Formatting a message, dropping a `File` and allocating memory are calls.

* **Take it first, and do everything else afterwards.** `let error = io::Error::last_os_error();` comes
  before the log line that uses it.
* **Read it only after a failure.** After a success it is an old value or nothing.
* **Know how this function reports.** Some return the code itself (the registry functions and most
  `pthread_*` calls), COM returns an `HRESULT`, and Winsock has `WSAGetLastError`. For those the last
  error says nothing.
* **Where 0 is also a proper result**, as in `SetWindowLongPtrW`, set the last error to 0 before the
  call, and read it when 0 comes back.
* **On Unix, `EINTR` means "try again"** for most calls that wait. The standard library does that for
  its own calls and not for yours.
* **Name the call in the error**, with the number (`[R:errors-name-what-failed]`): "access denied" alone
  does not say to what.

Failure-mode check, for each `last_os_error`: **what runs between the failing call and this line,
destructors included?**

## A callback given to foreign code catches its own panics, because one that escapes ends the process [R:a-panic-stops-at-a-foreign-caller]

> Partly held by type:held_ffi::call::guard + pack-detector:ast-grep[extern-fn-without-a-catch] where the controls pack is installed; code in a callback before its guard, and a callback made by a macro is held by this instruction alone, and without the pack so is the whole rule.

```rust
extern "system" fn on_event(context: *mut c_void, code: u32) -> u32 {
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `context` is the `&Handler` registered below, which outlives the registration.
        let handler = unsafe { &*context.cast::<Handler>() };
        handler.event(code)
    }));
    outcome.unwrap_or(ERROR_UNHANDLED_EXCEPTION)
}
```

A panic cannot travel through frames that Rust did not build. Since Rust 1.81 it aborts at the edge of
an `extern "C"` function. Before that, it was undefined behaviour.

* **Catch it in the outermost function**, and return the error value that the other side understands.
* **Put no logic there.** Convert the arguments, call a safe function that returns `Result`, and convert
  the answer. Then there is little that can panic.
* **Record the panic**, since the caller learns only a number.
* **`extern "C-unwind"`** exists for the case where both sides agree to let it pass.
* **With `panic = "abort"` nothing is caught.** The process ends at the first panic, so the rule is then
  not to panic at all.
* **The context pointer must outlive the last callback.** Unregister, wait until none is running, and
  only then free it.
* **A callback may arrive on another thread**, so what it reaches must be `Sync`.

For Python the same edge is `[R:a-panic-never-crosses-into-python]`.

Failure-mode check, for each `extern` function: **which line in it can panic, and what does the caller
receive then?**

## Make a reference only when all its promises hold; until then stay with raw pointers [R:a-reference-promises-more-than-a-pointer]

> Partly held by compiler:rustc::invalid_reference_casting + lint:clippy::mut_from_ref + pack-test:Miri where the controls pack is installed; an invented lifetime, and aliasing that no Miri test reaches is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits git2-rs 24344d7, 09269c6; libbpf-rs ac0ead9, c570d58; nix c98b13e -- read 2026-12-23, for what was added that day; the trybuild case run with rustc 1.100.1; gtk-rs-core 5002ac63, b5a4071e, read the same day, and the write through a shared reference run with Miri.

A `&T` promises that the address is aligned and not null, that a valid `T` is there, and that nobody
changes it while the reference lives. A `&mut T` promises that nobody else even looks. The optimiser
relies on all of this, whether or not you read anything.

* **Use `&raw const` and `&raw mut`** for the address of a field, so that no reference exists on the
  way: `&raw mut (*header).length`.
* **A pointer made from a reference reaches only what the reference covers.** From `&header` you may
  not step to the data behind the header, though the address is right. Keep the pointer to the whole
  buffer and derive both from it. The program prints the right value either way, and Miri reports the
  undefined behaviour. quinn fixed three of these in its control-message code (9e1c1e57,
  b4653802, b83e917b).
* **Give C a pointer from `&raw mut` when C writes through it.** `&out as *const u32 as *mut u32` compiles,
  and the optimiser may still treat `out` as constant. Debug and release builds printed the right number, and
  Miri reported a write through a shared reference. gtk-rs had this twice (5002ac63, b5a4071e).
  `clippy::ptr_cast_constness` marks the cast.
* **Read a packed or received structure with `read_unaligned`**, by value
  (`[R:a-byte-buffer-has-the-alignment-of-a-byte]`). A reference to a packed
  field does not compile (E0793).
* **Never have two `&mut` to one place**, not even briefly or on one thread. Get several from a slice
  with `split_at_mut`.
* **Memory that others change is never behind a plain reference**: shared memory, a buffer the kernel
  is still filling, a device register. Use atomics or raw pointers.
* **A reference to a `static mut` is refused by edition 2024.** Use an atomic, a `Mutex` or a
  `OnceLock`.
* **A slice needs a valid pointer even when it is empty.** `slice::from_raw_parts(null(), 0)` is
  undefined behaviour, and C often passes exactly that, so test for null first.
* **A lifetime made from a raw pointer is invented.** Tie it to something real in the signature, or the
  compiler accepts any. `fn name<'a>(&self) -> &'a CStr` hands out a `'static` string from a value about to be
  dropped. Three binding crates had shipped this; the repair is `&self -> &CStr`.
* **Tie it to the value that can free the memory, not to a longer one.** In libbpf-rs the name was tied to the
  object. Another method on the map could free it first (c570d58).
* **Hold that with a test that must not compile.** Write the wrong use in a file for `trybuild`, and expect
  `E0597`. No lint reports an invented lifetime.

Failure-mode check, for each `&*pointer`: **who else can write here while this reference lives?**

## Check a length returned by foreign code against the buffer, in the right unit, before using it [R:a-returned-length-is-checked-against-the-buffer]

> Partly held by lint:clippy::disallowed_methods[R:a-returned-length-is-checked-against-the-buffer] + lint:clippy::indexing_slicing + type:held_ffi::call::ask where the controls pack is installed; a length counted in characters and used as bytes, and `from_raw_parts` with a length from outside is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rust-openssl 1d109020, 5af6895c; rustix c9ad9d3 -- read 2026-12-23, for what was added that day.

```rust
loop {
    let capacity = u32::try_from(buffer.len())?;
    // SAFETY: the pointer and the capacity describe `buffer`, counted in UTF-16 units.
    let returned = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), capacity) };
    if returned == 0 { return Err(io::Error::last_os_error().into()); }
    if returned < capacity { return Ok(OsString::from_wide(&buffer[..returned as usize])); }
    buffer.resize(returned as usize, 0);
}
```

* **Three answers in one number**: failure, written, or needed. Read the documentation for each function
  and handle all three.
* **Ask, allocate, and ask again, in a loop.** What is measured can grow between the two calls.
* **Characters or bytes?** Most `W` functions count UTF-16 units. The registry functions and many
  structures count bytes. Off by a factor of two is an overflow.
* **With the NUL or without?** Often with it when it says what it needs, and without it when it says what
  it wrote.
* **Slice with bounds checks**, `&buffer[..n]`, and never with `get_unchecked` or `from_raw_parts` on a
  number from outside. A wrong length is then a panic and not a leak of memory.
* **A length that a callback returns is also from outside**, even if the callback is safe Rust. rust-openssl
  passed it on to C, which read past the buffer and sent the bytes to the peer. Compare it with the length of
  the slice you handed out.
* **Convert lengths with `try_from`**, and compute sizes with `checked_mul`.
* **Give the pair to one function**: a slice in the signature makes a pointer with the wrong length
  impossible to pass.

Failure-mode check, for each returned length: **if this number were the largest possible, what would the
next line do?**

## Every unsafe block says why it is sound, and holds one operation [R:an-unsafe-block-states-its-proof]

> Partly held by lint:clippy::undocumented_unsafe_blocks + lint:clippy::multiple_unsafe_ops_per_block + pack-detector:ast-grep[safety-without-a-reason] where the controls pack is installed; whether the stated reason is true is held by this instruction alone, and without the pack so is the whole rule.

`unsafe` does not switch checks off. It moves them from the compiler to you. The comment is the check.

```rust
// SAFETY: `index < self.len` was tested above, and the first `len` slots are
// initialised, which is this type's invariant.
let value = unsafe { self.slots.get_unchecked(index).assume_init_ref() };
```

* **Answer the callee's `# Safety` section point by point.** "The pointer is valid" repeats the
  question. Say which line made it valid, and what keeps it so.
* **One operation to a block**, so that each reason belongs to one act.
* **An `unsafe fn` lists what its caller must guarantee**, under `# Safety`. Its body still uses
  `unsafe` blocks. Edition 2024 warns where they are missing.
* **Mark a function `unsafe` if any argument can make it unsound**, even when every caller today is
  careful. A safe function must be sound for everything that compiles.
* **Turn the lints on**: `clippy::undocumented_unsafe_blocks`,
  `clippy::multiple_unsafe_ops_per_block`, and `unsafe_code = "forbid"` in each crate that needs none.
* **Speed is a reason only with a measurement** (`[R:verify-the-abstraction-compiled-away]`). Often the
  optimiser had already removed the bounds check.

Failure-mode check, for each block: **which later change elsewhere would make this comment false, and
would whoever makes it see it?**

## Reserved memory is not a value until it has been written, so hold it as MaybeUninit [R:memory-is-written-before-it-is-read]

> Partly held by lint:clippy::disallowed_methods[R:memory-is-written-before-it-is-read] + lint:clippy::uninit_vec + pack-test:Miri where the controls pack is installed; padding, and the one place where `set_len` is allowed is held by this instruction alone, and without the pack so is the whole rule.

```rust
let mut buffer: Vec<u8> = Vec::with_capacity(size);
// SAFETY: `read_into` writes at most `size` bytes to this address and returns how many.
let written = unsafe { read_into(buffer.as_mut_ptr(), size) };
assert!(written <= size);
// SAFETY: the first `written` bytes were initialised by the call above.
unsafe { buffer.set_len(written) };
```

* **`set_len` comes after the write**, with the number of bytes that were really written.
* **Start with `vec![0; n]`.** Zeroing is usually too cheap to notice, and nothing needs to be proved.
  Go on only with a measurement.
* **Use `MaybeUninit<T>`** for one value, or `[MaybeUninit<T>; N]` for an array, and `assume_init` once
  everything is written. `mem::uninitialized` is never right.
* **`mem::zeroed` is valid only where all zeros are a value.** References, `NonNull`, `Box` and function
  pointers have none. For a plain Windows structure it is the usual way.
* **Padding is uninitialised too.** Viewing a struct as bytes to write or to hash reads it. `zerocopy` and
  `bytemuck` refuse such types at compile time.
* **It can also leak.** Sending a buffer that was never filled sends old memory.
* **If a panic can happen half way**, the elements written so far are not dropped, or are dropped twice,
  unless a guard counts them.

Failure-mode check, for each `set_len` and `assume_init`: **which line wrote the last byte, and what if it
wrote fewer?**

## Implement Send or Sync by hand only with the reason written down, because the compiler had refused for one [R:send-and-sync-are-claims]

> Partly held by type:held_ffi::never_send + pack-detector:ast-grep[send-without-a-bound] + lint:clippy::non_send_fields_in_send_ty where the controls pack is installed; a raw pointer in a type that no such line covers, and a bound that is too weak is held by this instruction alone, and without the pack so is the whole rule.

Raw pointers are neither `Send` nor `Sync`, so that whoever builds on one has to decide. The error is a
question: may another thread use this, and drop it?

```rust
// SAFETY: the pointer is the only one to its allocation, as in `Box<T>`, so moving
// the owner to another thread moves the data with it.
unsafe impl<T: Send> Send for Buffer<T> {}
```

* **`Send`: another thread may own it and drop it.** False for a window, a COM object in an apartment, and
  a lock guard that must be released where it was taken.
* **`Sync`: two threads may use `&T` at once.** False as soon as a `&self` method changes something without
  a lock or an atomic.
* **Carry the bound over**: `T: Send` for `Send`, and usually `T: Sync` for `Sync`. Without it, your type
  smuggles an `Rc` across.
* **Decide the two separately.** Many foreign handles may move and may not be shared.
* **State "never" as well.** A `PhantomData` of `*const ()` as a field makes a type stay on its thread, whatever
  its other fields are.
* **Pin the decision with a test**: `const fn send<T: Send>() {} const _: () = send::<Buffer<u8>>();`.
* **Ask the library's documentation** which threads may call it. "Thread-safe" and "may be used from any
  one thread" are different promises.

Failure-mode check, for each such `impl`: **two threads hold this at the same moment and both call every
method: what goes wrong?**

## Tests over unsafe code run under Miri, because a passing test proves nothing about undefined behaviour [R:unsafe-code-runs-under-miri]

> Partly held by pack-detector:gates/unsafe-needs-miri.sh where the controls pack is installed; an unsafe block that no Miri test reaches is held by this instruction alone, and without the pack so is the whole rule.

```bash
rustup +nightly component add miri
cargo +nightly miri test -p the-crate-with-unsafe
```

Miri interprets the program and checks each access: bounds, alignment, initialisation, aliasing, data
races and leaks. It sees only what a test executes.

* **Run it on every change to the crate with the unsafe code**, as its own step of the gate. It is far
  slower than a normal run, so keep that crate small (`[R:unsafe-stays-behind-a-safe-type]`).
* **Miri cannot call most foreign functions.** Put them behind a trait or a `cfg(miri)` stub, and test the
  code around them. For the calls themselves use AddressSanitizer
  (`-Zsanitizer=address`, on Linux and macOS).
* **Try several schedules** for code with threads: `MIRIFLAGS="-Zmiri-many-seeds"`. Use `loom` to try all
  of them for a small structure.
* **Test another target** with `--target`: a big-endian and a 32-bit one find assumptions about layout.
* **Write tests for the edges**: empty, one element, full, a panic in the middle, a drop half way.
* **No report is not a proof.** It says that these runs were clean.

Failure-mode check: **which unsafe block does no Miri test execute?**

## Put unsafe code in one small module behind a type that cannot be misused [R:unsafe-stays-behind-a-safe-type]

> Partly held by compiler:rustc::unsafe_code[forbid] + lint:clippy::not_unsafe_ptr_arg_deref + pack-detector:ast-grep[public-field] where the controls pack is installed; a safe method that breaks the invariant of the type is held by this instruction alone, and without the pack so is the whole rule.

An unsafe block relies on facts made true elsewhere: a length, a non-null pointer, a lock that is held.
Whoever can change those facts can cause undefined behaviour from safe code.

* **The module is the boundary.** Private fields limit who can break the invariant to this file
  (`[R:private-fields-only]`). A `len` that the crate can set, beside a raw pointer, has made every line of the
  crate part of the proof.
* **Wrap each foreign function once**, in a safe function that takes and returns Rust types: a slice
  and not a pointer with a length, `Result` and not a code, an owned handle and not an integer.
* **Write the invariant on the type**, and let each `SAFETY` comment cite it.
* **Let types carry the conditions.** `NonNull<T>` for "never null", `&mut self` for "nobody else is
  using it", a lifetime for "not longer than the buffer", a typestate for "only after open"
  (`[R:typestate-for-protocols]`). Each is one sentence fewer to prove.
* **Look for a crate first.** `zerocopy`, `bytemuck`, `rustix`, `socket2` and `windows` have done many of
  these wrappers, and others have read them.
* **Keep it small enough to read in one sitting.** If a change to logic requires a look at unsafe
  code, the boundary is in the wrong place.

Failure-mode check, for each type that uses `unsafe`: **can I cause undefined behaviour from outside
this module without writing `unsafe`?**

## A role belongs to an edge endpoint, never to the thing at the end of it [R:role-is-an-edge-property]

> Also enforced by test:the_repository_derives_no_queue_role_from_a_spin_mode (documents) + test:spin_mode_does_not_change_a_single_queue_end_letter (renderers).

> Has recurred 2 time(s) since it was written; most recently 2026-08-30.

A service that writes into a queue is that queue's producer; one that reads from it is a consumer. Any
service is routinely both at once: a mid-chain hop consumes from its inbound queue and produces into
its outbound one. A role given to a whole service is correct only for a pure source or a pure sink, and
the diagram is wrong everywhere else.

* **Read a role from the direction of an edge**, never from a property of a service.
* **Read spin mode as a cost, not an identity.** It says how a service waits, and so how often an
  endpoint pays a socket crossing. It does not say what the service does with a queue. The cost is
  `SpinCost` and `HandoffSeverity` in `shared/src/model/handoff.rs`, and neither type can express a role,
  so neither can drift back into asserting one. Making the wrong statement unrepresentable is what ended
  this, after prose had failed three times.
* **When a correction is to a concept, search the whole repository for the claim** before calling it
  fixed. A derivation removed from the code lives on in the doc comments, and removed from those it
  lives on in the domain-knowledge section. Each fix here landed where the last reader complained,
  rather than everywhere the claim was made.
* **Pin the concept with a test, not the surface.**
  `spin_mode_does_not_change_a_single_queue_end_letter` would have failed on day one.

Failure-mode check: **if this service gained a second queue, in the other direction, would the role I
gave it still be true?**

## Seed data reaches only the installations that did not exist yet [R:seeded-data-needs-a-migration]

> Also enforced by test:the_catalogue_has_not_grown_without_a_migration_to_carry_it.

Adding a row to the built-in catalogue under `shared/src/model/ipc/catalog/` is **not** a code change on
its own. The code is correct, the suite is green, and the library in front of an existing user does not
change.

* **Add a version function in `server/src/db/migrations.rs` that calls `seed_builtin_library`, and
  bump `SCHEMA_VERSION`**, in the same change. Do this before touching the row count.
* **Test the upgrade, not only the outcome.** `test_db()` runs `migrate()` from v0, so a test database
  is always a fresh install and every test agrees with you.
  `v9_carries_the_chronicle_event_loop_row_into_an_existing_database` is the shape: open a database at
  the previous version, migrate it, and assert that the row arrived.
* **Seed on a version bump, never on every open.** Seeding on open would bring back every row a user
  deleted, on every restart, and deletion would stop meaning anything.
* **Respect a deletion in the migration.** `ipc_library_deleted` records them, and the seeder's insert
  carries `WHERE NOT EXISTS` against it. `restore-builtins` is the route that exists to undo one, and it
  clears the tombstones first.

Failure-mode check: **which databases does this change actually reach?** If the answer is "the ones
created after it ships", the migration is missing and the suite will not tell you.

`SEEDED_CATALOGUE_ROWS` fails the moment the row count moves without a version to carry it. That check
exists because the prose version of this rule did not hold.

## A character the UI draws must have a glyph in the faces the app actually loads [R:verify-the-glyph-exists]

> Also enforced by test:client/src/app/font_tests.rs + gate:verify.sh emoji_ban.

A character that renders in an editor, a terminal or a markdown preview proves nothing about the four
faces egui loads at runtime. The failure is silent: an empty box, not an error.

* **Ask the font stack, not the document.** `client/src/app/font_tests.rs` asks the real
  `FontDefinitions::default()`, the very stack the app builds, whether each non-ASCII character the UI
  draws has a glyph, in the proportional and monospace families both. What the table in CLAUDE.md claims
  is asserted against the thing it claims about.
* **Ban a whole uncovered block, not one codepoint.** `emoji_ban()` in `scripts/verify.sh` blocks
  astral emoji (U+1F000-U+1FAFF) and fullwidth forms (U+FF00-U+FFEF) in non-comment lines under
  `client/src`. Every member is equally uncovered, and banning one at a time is how the second one
  gets in.
* **Verify a substitute that an instruction file prescribes, like any other character.** This rule
  existed as prose, was read, and prescribed a codepoint that produced the exact defect it forbade. When
  the instruction itself is the defect, re-reading it does not help. Push the rule down a layer rather
  than restate it more firmly.

Failure-mode check, before any non-ASCII character reaches a widget: **which of the four loaded faces has
this glyph, and what asserted that?** If the answer is that it looked fine where it was typed, nothing has
been verified.

## Write a rule as an example, bold actions and one check question [R:a-rule-is-example-actions-and-check]

> Partly enforced by test:tests/house_form.rs::every_emitted_rule_reads_as_the_house_form (a bullet opening in bold, and a closing Failure-mode check whose bold text is a question, in every emitted rule); whether an example exists where one could, and comes first; whether the title states the claim and the error class names one mistake; whether the bold text is the action and the relations come last is held by this instruction alone.

> Written down from This library's house form: the SQL, shell, JavaScript, Go and pyo3 sets in rules/ at commit 20920cc -- read 2026-12-21.

```text
<front matter: the title is the claim; the error class is the mistake>

<a sentence or two stating the behaviour>

<an example that ran, where the rule has one>

* **The action, in bold.** One or two sentences of why.
* **The next action.** ...

Failure-mode check: **one question the reader can ask of their own work?**

<how this rule relates to others, one line each>
```

* **State the claim in the title**, as a sentence. The tag is its short name.
* **Name one mistake in the error class**, in one sentence: what the reader does, and what it
  causes. The explanation goes in the body.
* **Open the body with a sentence or two stating the behaviour, then an example** where one
  exists (`[R:an-example-carries-the-claim]`).
* **Give one action per bullet, opening with the action in bold**
  (`[R:the-action-comes-before-the-reason]`).
* **End with "Failure-mode check:"** and one bold question.
* **Put relations to other rules last**, one line each. Cite a rule; do not restate it
  (`[R:one-home-per-rule]`).
* **Write the sentences to the prose rules**: `[R:one-idea-per-sentence]`, `[R:say-what-to-do]`,
  `[R:the-verb-names-the-action]`, `[R:a-requirement-says-must]`.

Failure-mode check: **can a reader act on this rule from its title and its bold text alone?**

## A generator never overwrites content it did not generate [R:generate-guards-unversioned]

> Partly held by type:house_types::Plan + lint:clippy::disallowed_methods[std::fs::write] where the controls pack is installed; whether a generator that is a script, or in another language, checks the marker before it writes is held by this instruction alone, and without the pack so is the whole rule.

A generator that writes into a directory shared with hand-authored files must never overwrite a file it
did not itself generate.

* **Stamp every generated file with a marker** the generator can recognise on its next run.
* **Refuse to overwrite any target that lacks the marker.**
* **Check every target before writing any.** If one is unmarked, abort the whole write before touching
  disk, rather than leave a half-generated tree.

A dropped rule is a lost correction. A clobbered human file is a lost correction the tool itself
destroyed.

Failure-mode check: **if a person had written a file at this path by hand, what would this run do to
it?**

## Order by an explicit rank, not an incidental string sort [R:order-by-explicit-rank]

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**

## Keep secret-bearing, machine-local config out of a shared config repo [R:no-secrets-in-config-repo]

> Partly enforced by gate:listed-file-staged, and by pack-detector:gitleaks where the controls pack is installed; a secret inside a tracked, whitelisted file, a secret-bearing file not on the machine-local list, and a commit made with --no-verify is held by this instruction alone.

A repository of shared configuration sits beside files that look like configuration and must not be
shared.

* **Keep credentials, permission allowlists and per-machine settings out of the repository**, even
  (especially) when it is otherwise a config repository.
* **Version the shareable wiring in a file of its own**, separate from the secrets, so tracking the
  first never commits the second.
* **Rotate a secret that reached history.** Deleting it from the tree leaves it in every clone.

Failure-mode check: **could I publish this file as it stands, and would it be right on another
machine?**

## Verify a moved file is still tracked in a whitelist-gitignore repo [R:verify-tracked-after-move]

> Partly held by pack-test:moved-file-is-tracked where the controls pack is installed; whether a file that also changed its name or most of its content is still tracked is held by this instruction alone, and without the pack so is the whole rule.

A whitelist `.gitignore` ignores everything, then re-includes named paths. A file moved outside those
paths leaves version control with no error, and git reports only a deletion:

```bash
# .gitignore: /*  !/.gitignore  !/hooks/
mv hooks/run.sh bin/run.sh
git status --short                           #  D hooks/run.sh   (nothing about bin/)
git ls-files --error-unmatch bin/run.sh      # error: did not match any file(s); exit 1
git check-ignore -v bin/run.sh               # .gitignore:1:/*   bin/run.sh
```

* **After a move, ask git for the file at its new path**, with `git ls-files --error-unmatch`, before
  calling the change done.
* **Re-include the destination in `.gitignore` in the same change.**
* **Move with `git mv`.** It carries the index entry along, so the file stays tracked even at an
  ignored path. Re-include the path anyway: the next file added there is ignored.
* **Run the repository's tracking or deploy verification as the gate.** The failure is invisible
  precisely when you most assume the move was safe.

This is the class where a *correct* change has a silent side effect outside its own frame. On 2026-07-21
executables were moved out of an auto-writable directory for sound security reasons. The destination had
never been re-included, and the two scripts that made the rules monitor run at all existed on one disk
with no history for a day. `git status` showed two deletions, which read as intended.

Failure-mode check: **what did this correct change quietly stop tracking?**

(Clause recovered 2026-09-27. It survived only in the rules ledger's 2026-07-22 entry, in neither rule
home, until the 2026-08-16 audit found it and the port to this corpus did not carry it.)

<!-- relearn:generated v0.1.0 sha256=fa6e13b61b96055825b6dbb0587ba5d3176b079403ee4efd7807551a1b71b44f rules=R:a-wait-is-capped-before-it-grows,R:add-only-what-was-asked,R:an-ambiguous-write-target-is-a-question,R:anchor-outside-the-checked-partys-reach,R:case-collision,R:check-the-claim-you-inherit,R:delegate-a-fan-out,R:detector-excludes-own-definitions,R:diff-against-the-known-good-state,R:doc-currency,R:evidence-must-discriminate,R:guarantee-needs-a-reader,R:make-illegal-states-unrepresentable,R:measure-cost-per-task,R:measure-the-claim-not-a-subset,R:money-is-not-a-float,R:no-sentinel-values,R:no-silent-spend,R:no-stale-push-over-fresh,R:no-weak-model-for-judgment,R:one-home-per-rule,R:pin-eol-for-executable-text,R:prefer-by-construction,R:price-every-dependency,R:reconcile-wiring-at-start,R:repair-the-lying-artefact,R:review-against-contract-not-plan,R:revision-integrity,R:search-before-you-build,R:signal-needs-a-consequence,R:source-practice-from-its-artefact,R:verdict-survives-the-channel,R:verify-through-production-path,R:wired-artifact,R:a-cloned-folder-is-not-trusted,R:a-file-tool-checks-the-path-after-its-links,R:a-model-turn-is-for-judgment,R:a-stdio-server-owns-its-stdout,R:a-stopped-command-takes-its-children,R:a-tool-answer-has-a-size-limit,R:a-tool-call-keeps-its-result,R:a-tool-call-with-broken-arguments-does-not-run,R:a-tool-name-is-short-and-unique,R:a-tools-failure-goes-back-to-the-model,R:an-approval-covers-every-command-in-the-text,R:a-mask-knows-one-spelling,R:a-secret-is-a-type-that-will-not-print,R:a-secret-is-not-an-argument,R:a-stored-secret-is-never-read-back,R:a-url-can-hold-a-password,R:employer-identity-not-in-public-artefacts,R:names-travel-with-the-quote,R:no-tool-attribution-in-public-artefacts,R:report-the-hit-not-the-match,R:repository-private-by-default,R:a-bounds-check-is-on-the-register-it-guards,R:a-bpf-loader-holds-cap-bpf-not-root,R:a-bpf-program-lives-as-long-as-its-last-reference,R:a-bpf-program-loads-on-every-kernel-it-ships-to,R:a-bpf-record-is-defined-once,R:a-bpf-timestamp-names-its-clock,R:a-dropped-event-is-counted,R:a-full-map-refuses-the-update,R:a-kernel-field-is-read-through-core,R:a-kfunc-is-probed-on-the-running-kernel,R:a-kprobe-names-a-symbol-the-compiler-chose,R:a-map-walk-is-not-a-snapshot,R:a-packet-header-may-not-be-in-the-linear-part,R:a-per-cpu-buffer-has-one-user-at-a-time,R:a-probe-runs-on-the-core-it-traces,R:a-shared-bpf-counter-is-per-cpu-or-atomic,R:a-skeleton-is-configured-before-load,R:a-syscall-number-needs-its-abi,R:a-verifier-rejection-is-read-at-its-instruction,R:a-context-is-passed-and-honoured,R:a-duration-keeps-its-unit,R:a-failed-step-releases-what-came-before,R:a-loop-exit-names-what-it-leaves,R:a-loop-that-ends-is-asked-why,R:a-nil-pointer-in-an-interface-is-not-nil,R:a-panic-stays-inside-its-package,R:a-pooled-buffer-is-not-yours-after-put,R:a-slice-shares-its-backing-array,R:a-time-is-compared-with-equal,R:a-trim-takes-a-set-of-characters,R:a-zero-value-is-a-state,R:an-empty-string-splits-into-one-element,R:an-integer-conversion-wraps-silently,R:an-iota-constant-is-not-a-closed-set,R:defer-runs-when-the-function-returns,R:every-error-is-checked-and-wrapped,R:every-goroutine-has-a-way-to-stop,R:filepath-is-for-this-machine-only,R:only-the-sender-closes-a-channel,R:shared-state-is-locked-or-owned,R:the-go-compiler-is-not-the-whole-checker,R:the-go-directive-decides-loop-semantics,R:a-fatal-log-runs-no-defer,R:a-retry-limit-counts-retries,R:a-second-try-needs-a-new-body,R:a-started-process-is-waited-for,R:a-wrapped-writer-keeps-its-abilities,R:an-address-is-joined-by-the-library,R:an-announced-length-is-a-claim,R:an-error-answer-ends-the-handler,R:an-http-call-has-a-timeout-and-closes-its-body,R:decoded-json-is-not-validated,R:a-control-is-a-native-element,R:a-layout-follows-the-text-direction,R:a-layout-holds-at-320-pixels,R:a-page-follows-the-readers-settings,R:a-page-starts-with-five-lines,R:a-page-states-what-it-may-load,R:a-table-holds-data-and-names-its-headers,R:an-id-names-one-element-that-exists,R:an-image-says-what-it-is-for,R:colour-is-never-the-only-signal,R:every-field-has-a-label,R:focus-is-seen-and-comes-back,R:focus-moves-out-before-a-part-is-hidden,R:headings-and-landmarks-are-the-outline,R:specificity-stays-flat-with-layers,R:a-credential-stays-with-its-origin,R:a-cross-origin-grant-names-its-origins,R:a-forwarded-address-is-a-claim,R:a-get-changes-nothing,R:a-handler-stops-when-its-client-leaves,R:a-list-comes-in-pages,R:a-local-server-checks-host-and-origin,R:a-path-has-one-form-before-it-is-judged,R:a-proxy-removes-the-headers-it-sets,R:a-request-is-parsed-before-the-handler,R:a-retried-request-acts-once,R:a-return-address-is-parsed-before-it-is-followed,R:a-server-checks-the-address-it-connects-to,R:a-server-finishes-what-it-accepted,R:a-shared-cache-keys-on-all-that-shaped-the-answer,R:a-signed-in-user-is-a-type,R:a-size-limit-counts-the-unpacked-bytes,R:a-status-says-who-must-act,R:an-answer-is-not-the-database-row,R:an-error-answer-hides-the-cause,R:an-uploaded-file-is-not-a-page-of-yours,R:every-request-has-a-limit,R:a-credential-expires-and-has-an-owner,R:a-disabled-account-loses-its-sessions-and-tokens,R:a-federated-trust-pins-the-subject,R:a-forks-code-never-runs-with-your-secrets,R:a-grant-ends-when-its-reason-ends,R:a-grant-is-derived-from-use,R:a-one-time-code-is-spent-in-one-step,R:a-passkey-is-two-factors-only-with-uv,R:a-principal-is-one-human-or-one-workload,R:a-secret-is-compared-in-constant-time,R:a-sign-in-starts-a-new-session,R:a-token-is-verified-not-decoded,R:a-webauthn-ceremony-is-verified-server-side,R:a-workload-holds-no-stored-key,R:an-answer-does-not-say-who-has-an-account,R:an-email-address-is-not-an-identity,R:an-iam-change-is-reviewed-as-code,R:an-ldap-bind-needs-a-password,R:an-oauth-client-uses-pkce-and-exact-redirects,R:authorization-is-per-object-and-fails-closed,R:phishing-resistant-means-origin-bound,R:recovery-is-the-weakest-authenticator,R:standing-privilege-is-elevation-that-expires,R:text-in-an-ldap-filter-is-escaped,R:a-count-of-zero-ends-the-loop,R:a-hash-map-has-no-order,R:a-key-marks-where-each-part-ends,R:a-mapped-file-can-shrink,R:a-path-prefix-ends-at-a-separator,R:nested-input-has-a-depth-limit,R:the-last-block-can-be-full,R:a-case-change-names-its-locale,R:a-map-function-leaves-the-map-alone,R:a-permit-is-given-back-once-on-every-path,R:a-repeating-task-catches-its-own-errors,R:a-speculated-path-deoptimises-when-the-input-changes,R:a-view-is-not-a-copy,R:a-wrapper-type-is-not-free-here,R:an-int-sum-wraps-without-a-word,R:an-interrupt-is-passed-on,R:close-what-you-open,R:design-for-inheritance-or-forbid-it,R:elapsed-time-is-a-nanotime-difference,R:equality-is-one-contract,R:exceptions-name-what-failed,R:identity-is-not-equality-for-boxes,R:no-reference-to-internals-escapes,R:null-is-not-a-value,R:publish-safely-or-not-at-all,R:seal-the-alternatives,R:serializable-is-a-second-constructor,R:a-binding-is-const-and-never-var,R:a-callback-receives-more-than-you-named,R:a-callback-you-were-given-can-throw,R:a-caught-value-is-unknown,R:a-date-string-says-its-zone,R:a-delay-is-a-minimum-and-has-a-ceiling,R:a-dictionary-is-a-map,R:a-fetch-resolves-on-an-error-status,R:a-global-regex-keeps-its-place,R:a-key-press-may-belong-to-the-input-method,R:a-listener-is-removed-by-its-owner,R:a-long-task-blocks-every-other,R:a-method-passed-is-unbound,R:a-number-is-not-an-integer,R:a-regex-can-take-exponential-time,R:a-string-is-counted-in-code-units,R:an-array-is-walked-with-for-of,R:an-error-event-needs-a-listener,R:an-import-cycle-reads-a-name-too-early,R:an-install-runs-other-peoples-code,R:every-promise-is-awaited-or-handled,R:json-drops-what-it-cannot-say,R:nullish-is-not-falsy,R:plain-javascript-can-be-type-checked,R:readonly-is-a-compile-time-promise,R:sort-takes-a-comparator,R:state-read-before-an-await-is-stale-after-it,R:text-never-becomes-html,R:a-field-from-the-wire-declares-its-byte-order,R:a-gpl-only-symbol-needs-a-gpl-module,R:a-large-local-does-not-fit-the-kernel-stack,R:a-message-on-a-hot-path-is-rate-limited,R:a-module-is-built-by-its-target-kernels-tree,R:a-module-is-signed-for-the-kernel-that-enforces-it,R:a-module-is-tested-on-a-debug-kernel,R:a-spinlock-disables-every-context-that-takes-it,R:a-struct-for-user-space-is-zeroed-first,R:a-user-pointer-is-copied-once-and-checked,R:an-allocation-from-a-count-uses-the-checked-helpers,R:an-allocation-under-a-reclaim-lock-does-no-reclaim,R:an-error-pointer-is-tested-with-is-err,R:an-in-kernel-api-is-checked-per-release,R:an-ioctl-struct-is-the-same-for-32-bit,R:every-return-gives-back-the-lock,R:exit-waits-for-everything-init-started,R:init-unwinds-in-reverse-what-it-did,R:jiffies-are-compared-with-time-after,R:nothing-sleeps-in-atomic-context,R:a-cpu-number-is-not-below-the-cpu-count,R:a-measurement-matches-the-regime-it-reports,R:a-queue-without-a-bound-has-no-overload-behaviour,R:a-sleeper-looks-again-after-it-says-it-sleeps,R:a-structure-keeps-the-regime-it-was-proved-under,R:allocated-is-not-resident,R:answer-the-requirement-at-its-layer,R:attack-the-design-in-a-second-pass,R:no-allocation-on-the-hot-path,R:no-coordinated-omission,R:no-false-sharing-on-a-hot-line,R:no-retry-loop-on-a-contended-path,R:no-stall-inside-a-publication-window,R:no-syscall-on-a-bounded-path,R:profiler-samples-where-it-can-stop,R:transient-state-is-not-a-terminal-state,R:verify-ordering-on-the-weakest-target,R:claude-md-recreates-the-project,R:decisions-log-records-rejected-alternatives,R:definition-of-done-every-change,R:features-ledger-names-its-artefact,R:five-files-no-more,R:a-condition-comes-before-its-instruction,R:a-requirement-says-must,R:an-example-carries-the-claim,R:one-idea-per-sentence,R:say-what-to-do,R:the-action-comes-before-the-reason,R:the-verb-names-the-action,R:a-boundary-crossing-is-not-free,R:a-long-rust-call-answers-ctrl-c,R:a-panic-never-crosses-into-python,R:a-pyclass-borrow-is-checked-at-runtime,R:a-pyclass-holding-python-objects-traverses-them,R:a-pyclass-says-how-it-pickles,R:a-rust-error-maps-to-a-python-exception-type,R:a-rust-thread-pool-does-not-survive-a-fork,R:detach-from-the-interpreter-for-long-rust-work,R:never-block-on-a-rust-lock-while-attached,R:parse-python-input-at-the-pyo3-boundary,R:ship-type-stubs-with-the-extension,R:test-the-extension-through-python,R:a-bool-passes-as-an-int,R:a-cached-method-keeps-its-instance,R:a-cancelled-await-leaves-shared-state-whole,R:a-closure-binds-the-name-not-the-value,R:a-copy-is-one-level-deep,R:a-coroutine-never-blocks-the-loop,R:a-datetime-carries-its-zone,R:a-default-argument-is-evaluated-once,R:a-forked-child-has-locks-and-no-threads,R:a-kept-exception-keeps-its-frames,R:a-match-ends-in-assert-never,R:a-string-is-a-list-of-letters,R:a-type-hint-is-checked-or-it-is-a-comment,R:a-value-type-is-frozen-and-validated,R:a-with-block-owns-the-resource,R:an-exception-survives-pickling,R:an-iterator-is-consumed-once,R:an-operator-returns-notimplemented,R:catch-only-what-you-can-handle,R:close-an-async-generator-with-aclosing,R:every-task-has-an-owner,R:open-names-its-encoding,R:subprocess-run-checks-its-exit,R:the-gil-is-not-a-lock,R:truthiness-is-not-presence,R:a-clause-is-antt-not-rust,R:a-fact-crosses-a-call-only-if-stated,R:a-foreign-contract-is-an-axiom,R:a-name-in-a-clause-pattern-binds,R:a-proof-never-weakens-the-claim,R:a-rattle-name-is-copied-not-guessed,R:a-rattle-panic-runs-no-destructor,R:a-value-is-linear-until-it-is-drop,R:a-verdict-bounds-no-stack-or-time,R:a-verdict-is-of-the-sources-it-read,R:an-operator-is-an-obligation-not-a-check,R:break-the-body-to-test-the-contract,R:only-a-program-build-gives-a-verdict,R:proved-safe-is-not-proved-correct,R:rattle-is-a-research-preview,R:settle-the-design-before-proving,R:the-rust-dialect-is-not-rust,R:a-macro-names-its-paths-in-full,R:a-rust-file-holds-more-than-rust,R:async-all-the-way,R:borrow-in-signatures,R:bytes-from-outside-never-reach-a-panic,R:design-types-first,R:each-feature-builds-alone,R:errors-name-what-failed,R:justify-every-clone,R:module-visibility-is-deliberate,R:must-use-on-consequential-returns,R:newtype-liberally,R:no-anyhow-in-libraries,R:no-let-underscore-on-a-local,R:no-unwrap-in-production,R:parse-dont-validate,R:parse-wide-then-range-check,R:private-fields-only,R:seal-closed-trait-sets,R:typestate-builder-for-required-fields,R:typestate-for-protocols,R:verify-the-abstraction-compiled-away,R:xplat-fixtures,R:a-canonical-path-is-for-comparing,R:a-closed-pipe-is-a-normal-end,R:a-comparator-is-a-total-order,R:a-path-is-not-a-string,R:a-refcell-borrow-ends-before-other-code-runs,R:a-string-is-cut-at-a-char-boundary,R:an-exit-runs-no-destructor,R:an-iterator-drops-the-errors-it-is-told-to-skip,R:an-unsigned-subtraction-checks-first,R:the-lowest-integer-has-no-positive,R:with-extension-cuts-at-the-last-dot,R:a-check-before-the-lock-is-made-again-inside,R:a-file-is-on-disk-before-its-name-points-to-it,R:a-rename-stays-on-one-file-system,R:a-state-is-recorded-before-it-is-announced,R:a-wakeup-finds-only-those-who-sleep,R:a-worker-that-stops-tells-its-waiters,R:an-argument-is-read-not-edited,R:only-your-own-code-runs-under-a-lock,R:a-command-in-a-loop-eats-its-input,R:a-declaration-hides-its-commands-exit,R:a-destructive-path-is-proved-non-empty,R:a-failed-cd-stops-the-script,R:a-filename-can-be-anything,R:a-function-returns-its-last-commands-status,R:a-lock-is-taken-in-one-step,R:a-loop-over-nothing-is-not-a-pass,R:a-piped-loop-runs-in-a-subshell,R:a-pipeline-reports-its-last-command,R:a-process-substitution-loses-its-exit,R:a-redirect-empties-its-target-first,R:a-sourced-file-runs-in-the-callers-shell,R:a-temporary-path-is-private,R:a-test-operator-is-not-arithmetic,R:a-tool-has-many-authors,R:a-tools-output-depends-on-the-locale,R:a-value-in-a-pattern-is-a-pattern,R:a-value-is-printed-with-printf,R:an-unmatched-glob-is-its-own-text,R:cleanup-lives-in-an-exit-trap,R:curl-calls-an-error-page-a-success,R:errexit-is-off-inside-a-condition,R:never-build-a-command-from-text,R:quote-every-expansion,R:shell-stays-small-and-checked,R:the-shebang-names-the-shell-it-needs,R:uname-names-the-kernel,R:a-column-type-is-a-hint-unless-strict,R:a-constraint-admits-null,R:a-foreign-key-is-checked-only-if-switched-on,R:a-join-multiplies-before-it-sums,R:a-long-name-is-cut-without-an-error,R:a-migration-is-tested-on-old-data,R:a-migration-runs-whole-or-not-at-all,R:a-read-then-write-is-one-transaction,R:a-schema-change-takes-a-lock,R:a-statement-has-a-limit-on-its-parameters,R:a-table-rebuild-can-delete-the-children,R:a-value-is-bound-never-spliced,R:a-write-checks-how-many-rows-it-changed,R:a-write-transaction-says-so-at-the-start,R:an-aggregate-over-nothing-is-null,R:an-index-is-used-only-if-the-plan-says-so,R:an-outer-join-is-undone-by-where,R:not-in-with-a-null-matches-nothing,R:postgres-text-refuses-the-nul,R:replace-is-a-delete,R:rows-are-locked-in-one-order,R:rows-have-no-order-unless-asked,R:search-text-is-escaped-for-like,R:a-dropped-future-stops-at-its-await,R:a-fan-out-has-a-limit,R:a-lagging-receiver-is-not-a-closed-one,R:a-lock-is-hidden-behind-sync-methods,R:a-poll-keeps-the-latest-waker,R:a-spawned-task-has-an-owner,R:a-spawned-task-loses-its-context,R:a-timer-in-a-select-loop-starts-again,R:a-tokio-file-is-flushed-before-it-is-dropped,R:an-interval-catches-up-in-a-burst,R:async-tests-run-on-paused-time,R:blocking-work-cannot-be-cancelled,R:every-outside-wait-has-a-deadline,R:shutdown-waits-for-what-was-started,R:a-bundler-strips-types-it-never-checks,R:a-declaration-depends-on-what-it-names,R:a-discriminated-union-ends-in-never,R:a-response-is-unknown-until-parsed,R:a-type-over-a-union-says-if-it-distributes,R:an-optional-property-says-if-undefined-fits,R:any-as-and-bang-switch-the-checker-off,R:brand-a-domain-identifier,R:each-export-names-its-types,R:test-the-javascript-you-ship,R:a-buffer-belongs-to-the-kernel-until-it-completes,R:a-byte-buffer-has-the-alignment-of-a-byte,R:a-c-string-outlives-its-pointer,R:a-callers-code-can-panic-half-way,R:a-foreign-type-states-its-layout,R:a-handle-closes-itself,R:a-last-error-is-read-at-once,R:a-panic-stops-at-a-foreign-caller,R:a-reference-promises-more-than-a-pointer,R:a-returned-length-is-checked-against-the-buffer,R:an-unsafe-block-states-its-proof,R:memory-is-written-before-it-is-read,R:send-and-sync-are-claims,R:unsafe-code-runs-under-miri,R:unsafe-stays-behind-a-safe-type,R:role-is-an-edge-property,R:seeded-data-needs-a-migration,R:verify-the-glyph-exists,R:a-rule-is-example-actions-and-check,R:generate-guards-unversioned,R:order-by-explicit-rank,R:no-secrets-in-config-repo,R:verify-tracked-after-move -- DO NOT EDIT; regenerate with `relearn build` -->
