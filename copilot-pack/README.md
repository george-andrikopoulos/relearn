# Copilot pack — installation

A self-contained drop-in that loads this repository's rule library into GitHub Copilot
as custom instructions. Download this folder, copy one file into your repository, done.

## What is in here

```
copilot-pack/
├── README.md                          this file
└── .github/
    └── copilot-instructions.md        467 rules, 16211 lines — the instruction file
```

The instruction file is **generated** by `relearn build --targets copilot` from the
neutral rule library in [`rules/`](../rules). It carries every rule in the library:

| Layer | Rules | What they cover |
|---|---:|---|
| `global` | 34 | The controls that keep the repository discipline honest, plus language-agnostic verification, provenance and cost reasoning — see below |
| `domain-project-files` | 5 | The repository discipline's standing documents: the five-file set, the charter, the decisions log, the regression ledger and the definition of done — see below |
| `domain-disclosure` | 10 | What may leave for a public audience: employer identity, tool attribution, repository visibility, quoting an incident, and reporting a hit without reprinting it |
| `domain-shared-state` | 8 | State that more than one thread, task, process or caller sees, in any language — recording before announcing, answering the waiters, callbacks under a lock, checking again inside it, replacing a file, and the caller's own object |
| `domain-input-output` | 7 | What a program reads from others and writes for others, in any language — a limit on nesting, and an order for what comes out of a hash map |
| `domain-rust` | 23 | The complete Rust type-driven design discipline, with bytes from outside, cutting strings and total orders — see below |
| `domain-rust-std` | 11 | What the Rust standard library does that surprises — paths, closed pipes, unsigned subtraction, float order, `RefCell`, `exit` |
| `domain-tokio` | 14 | Async Rust on tokio — who owns a task, what a dropped future leaves behind, deadlines, blocking work, locks, channels, intervals, fan-out, select loops, shutdown, tracing across tasks and paused time in tests, and wakers in a hand-written poll |
| `domain-http-api` | 22 | HTTP services, with axum for the examples — parsing, status codes, error answers, retries, safe methods, limits, disconnecting clients, shutdown, paging, response types, authentication as a type, CORS and forwarded headers; credentials on redirects and shared caches |
| `domain-unsafe-rust` | 15 | Unsafe Rust, FFI and Windows calls — safety comments, safe wrappers, handles, last errors, panics in callbacks, references, layout, strings, uninitialised memory, Miri, `Send` and `Sync`, and returned lengths |
| `domain-ebpf` | 19 | eBPF programs and their loaders, with libbpf and aya — CO-RE field reads, probing kfuncs, attach points the compiler chose, verifier rejections, bounds checks, full maps, per-CPU counters, dropped events, program lifetime, isolated cores, capabilities, configuration before load, shared records and the kernel matrix |
| `domain-kernel-module` | 20 | Loadable Linux kernel modules — the target kernel's tree, in-kernel API changes, unwinding `init`, waiting in `exit`, atomic context, spinlock variants, checked size arithmetic, user pointers, zeroed structs for user space, error pointers, GPL-only symbols, rate-limited messages, debug kernels and signing |
| `domain-low-latency` | 17 | Mechanism and measurement discipline for latency-sensitive work: contended paths, publication windows, memory ordering, and the instruments that report confidently wrong numbers |
| `domain-java` | 20 | The Java language discipline — nullability, equality, sealed alternatives, safe publication, resource and inheritance rules |
| `domain-python` | 25 | The Python language discipline — defaults and closures, aliasing and iterators, None and truthiness, a type checker in the gate, frozen value types, exceptions, resources, asyncio, threads, encodings, datetimes and subprocesses, and cancellation at an await |
| `domain-pyo3` | 13 | The boundary between the two — Rust extensions for Python with PyO3: panics and error mapping, parsing at the signature, crossing cost, detaching and lock ordering, pyclass borrows and GC, stubs and testing through Python |
| `domain-javascript` | 28 | The JavaScript runtime discipline (browser and Node), which TypeScript needs too — promises, nullish values, numbers, sorting, dates, `this`, dictionaries, caught values, shallow copies, the event loop, slow and stateful patterns, listeners, HTML injection, `fetch`, races across `await`, `const` and strict mode, import cycles, text length, JSON, streams, extra arguments, arrays, timers, type-checking plain JavaScript, and installs, and callbacks that throw |
| `domain-typescript` | 10 | The TypeScript type discipline — tsc in the gate, `any`/`as`/`!`, parsing at the boundary, discriminated unions, brands and module resolution |
| `domain-go` | 23 | The Go language discipline — vet, staticcheck and `-race` in the gate, errors, nil interfaces, goroutines, contexts, shared state, slices, the `go` directive, `defer`, channels, HTTP, zero values, `iota`, JSON decoding, panics and integer conversion, releasing after a failed step, announced lengths and pooled buffers |
| `domain-go-service` | 10 | Go servers, clients and the processes they start — bodies, retries, error answers, wrapped writers, child processes |
| `domain-rattle` | 17 | The Rattle language discipline (Anthropic's Rust-like verified language) — what counts as a verdict, contracts that say less than they read, AnTT inside clauses, operators as obligations, invariants, foreign axioms, resource limits, linear types, panics, the Rust dialect, proof order and research-preview status |
| `domain-shell` | 28 | The shell scripting discipline (bash and POSIX sh) — pipelines and `pipefail`, where `set -e` does not apply, quoting, `cd` and destructive paths, subshells, globs, shared input, redirects, traps, file names, shebangs, injection, arithmetic, checks that found nothing, and ShellCheck, and what a function returns |
| `domain-sql` | 23 | SQL and schema migrations, with SQLite and PostgreSQL named where they differ — bound values, nulls in filters, constraints and aggregates, joins, ordering, upserts, lost updates, write transactions, query plans, migrations and locks |
| `domain-html` | 15 | HTML and CSS — native controls, labels, images, the page's first lines, headings, contrast, focus, narrow layouts, layers, the reader's settings, content policy and tables |
| `domain-iam` | 24 | Identity and access management — workload identity federation and its trust conditions, token verification, credential lifetime, FIDO2/WebAuthn and passkeys, recovery, least privilege, object-level authorization, principals, just-in-time elevation, deprovisioning, OAuth and IAM as reviewed code, and one-time codes |
| `domain-agent-tooling` | 11 | Building tools and tool loops for agents: where a model turn earns its round trip and where a script should carry the chain instead |
| `domain-prose` | 7 | Writing instructions and rules for people and models — the action first, conditions before instructions, one idea per sentence, positive instructions, actors as subjects, must for requirements, examples that ran |
| `project-*` | 8 | Rules belonging to the `relearn`, `stochos-lab` and `design-architecture-tool` repositories specifically |

These counts are hand-written, and they went wrong exactly as you would expect while
nothing read them: this table said 27 / 18 / 7 for long enough to sum to 52 while the
line above it said 57, and the `domain-low-latency` layer was missing from it altogether.
**Since 2026-09-13 `tests/pack_counts.rs` checks the two above the table** — the
instruction file's rule count and its line count — against the generated file, and it
caught this page claiming 83 rules against 84 on 2026-09-19. The per-layer breakdown in
the table is **still unchecked**, because no single generated file holds it. For that one,
`grep -c '^home = ' ../rules/*.md` grouped by home is the reading that cannot rot.
`[R:doc-currency]` `[R:signal-needs-a-consequence]`

### The repository discipline

The four standing documents and the checks that keep them true — the subject of
*Aiming the Stochastic Machine*, and the discipline this repository is itself built on.

The documents: `five-files-no-more` (the set, and resisting a sixth),
`claude-md-recreates-the-project` (the charter's recreation standard),
`decisions-log-records-rejected-alternatives` (the architecture log — the why *and* what
was refused), `features-ledger-names-its-artefact` (the regression ledger with teeth),
`definition-of-done-every-change` (the five checks that run on every fix).

The controls that keep enforcement honest — these are the ones that fail quietly:
`wired-artifact` (a success check must consume evidence nothing else can forge),
`guarantee-needs-a-reader` (a prose safety claim names what enforces it, or goes),
`verdict-survives-the-channel` (the check was right and its answer was lost on the way
to the reader — a pipeline reports its last stage, a filter crops the verdict),
`reconcile-wiring-at-start` (a correctly-wired control can go dark and say nothing),
`no-stale-push-over-fresh` (a mirror script must know which side is authoritative),
`detector-excludes-own-definitions` (a self-matching check is always red, so it gets
muted), `revision-integrity` (restructuring silently breaks references the author cannot
see), `case-collision` (two names differing only by case are one file on NTFS).

Three about what a record costs, and who pays: `price-every-dependency` (a dependency is
a decision that arrives as one line in a manifest, and the decision to take *none* leaves
no artifact at all, so a crate already refused is added by the next session),
`names-travel-with-the-quote` (quoting an incident carries its names past the gate that
was holding them — a gate scans its own tree, and the quotation travels without it),
`report-the-hit-not-the-match` (searching for a thing whose whole problem is that it
exists means the output is another copy of it: report location, count and length, never
the matched text, and never a field that can contain it).

And one about whose call a cost is: `no-silent-spend` — a trade of the user's time
against their money against thoroughness is theirs to make, put as a one-line costed
fork at the moment it arises. It is symmetrical: quietly spending more to be thorough
is exactly as wrong as quietly spending less to be quick.

### The rules that came from other projects' bug fixes

Each names the commits it was written from, and holds in every language. Six are the `shared-state` home:
`a-state-is-recorded-before-it-is-announced`, `a-worker-that-stops-tells-its-waiters`,
`only-your-own-code-runs-under-a-lock`, `a-check-before-the-lock-is-made-again-inside`,
`a-file-is-on-disk-before-its-name-points-to-it`, `an-argument-is-read-not-edited`. One is global:
`a-wait-is-capped-before-it-grows`.

### The Rust set

All 34 Rust rules are included. Types and boundaries: `design-types-first`,
`newtype-liberally`, `parse-dont-validate`, `parse-wide-then-range-check`,
`private-fields-only`, `typestate-for-protocols`, `typestate-builder-for-required-fields`,
`seal-closed-trait-sets`, `module-visibility-is-deliberate`. Errors and outcomes:
`errors-name-what-failed`, `no-anyhow-in-libraries`, `no-unwrap-in-production`,
`must-use-on-consequential-returns`, `no-let-underscore-on-a-local`,
`bytes-from-outside-never-reach-a-panic`,
`a-string-is-cut-at-a-char-boundary`, `a-comparator-is-a-total-order`. Ownership and cost: `justify-every-clone`,
`borrow-in-signatures`, `async-all-the-way`, `verify-the-abstraction-compiled-away`.
Testing: `xplat-fixtures`. And `a-rust-file-holds-more-than-rust` says which other set to open for SQL, an
HTTP handler or `unsafe` code inside a `.rs` file.

Together with the global rules on illegal states and sentinel values, this is the
whole discipline: the type system carries the guarantee, property tests carry the
behavioural laws types cannot encode, and unit tests are regression pins.

Added 2026-12-23, from bugs that other projects fixed: `a-canonical-path-is-for-comparing`,
`a-closed-pipe-is-a-normal-end`, `a-macro-names-its-paths-in-full`, `a-path-is-not-a-string`,
`a-refcell-borrow-ends-before-other-code-runs`, `an-unsigned-subtraction-checks-first`,
`each-feature-builds-alone`.

Added 2026-12-23, from bugs that other projects fixed: `an-exit-runs-no-destructor`,
`an-iterator-drops-the-errors-it-is-told-to-skip`, `the-lowest-integer-has-no-positive`,
`with-extension-cuts-at-the-last-dot`.

### The tokio, HTTP and unsafe Rust sets

All 51 are included. The behaviours the first 37 quote were run first, on tokio 1.55, axum 0.8.9 and Rust 1.96, on
Windows 11, and their Rust samples compile. Tokio: `a-spawned-task-has-an-owner`, `a-dropped-future-stops-at-its-await`,
`every-outside-wait-has-a-deadline`, `blocking-work-cannot-be-cancelled`,
`a-lock-is-hidden-behind-sync-methods`, `a-lagging-receiver-is-not-a-closed-one`,
`an-interval-catches-up-in-a-burst`, `a-fan-out-has-a-limit`,
`a-timer-in-a-select-loop-starts-again`, `shutdown-waits-for-what-was-started`,
`a-spawned-task-loses-its-context`, `a-poll-keeps-the-latest-waker`, `async-tests-run-on-paused-time`.

HTTP: `a-request-is-parsed-before-the-handler`, `a-status-says-who-must-act`,
`an-error-answer-hides-the-cause`, `a-retried-request-acts-once`, `a-get-changes-nothing`,
`every-request-has-a-limit`, `a-handler-stops-when-its-client-leaves`,
`a-server-finishes-what-it-accepted`, `a-list-comes-in-pages`, `an-answer-is-not-the-database-row`,
`a-signed-in-user-is-a-type`, `a-cross-origin-grant-names-its-origins`,
`a-forwarded-address-is-a-claim`, `a-credential-stays-with-its-origin`,
`a-shared-cache-keys-on-all-that-shaped-the-answer`.

Unsafe: `an-unsafe-block-states-its-proof`, `unsafe-stays-behind-a-safe-type`, `a-handle-closes-itself`,
`a-last-error-is-read-at-once`, `a-panic-stops-at-a-foreign-caller`,
`a-reference-promises-more-than-a-pointer`, `a-foreign-type-states-its-layout`,
`a-c-string-outlives-its-pointer`, `memory-is-written-before-it-is-read`,
`unsafe-code-runs-under-miri`, `send-and-sync-are-claims`,
`a-returned-length-is-checked-against-the-buffer`.

Added 2026-12-23, from bugs that other projects fixed: `a-local-server-checks-host-and-origin`,
`a-path-has-one-form-before-it-is-judged`, `a-return-address-is-parsed-before-it-is-followed`,
`a-server-checks-the-address-it-connects-to`, `a-callers-code-can-panic-half-way`.

Added 2026-12-23, from bugs that other projects fixed: `a-tokio-file-is-flushed-before-it-is-dropped`,
`a-proxy-removes-the-headers-it-sets`, `a-size-limit-counts-the-unpacked-bytes`,
`an-uploaded-file-is-not-a-page-of-yours`, `a-buffer-belongs-to-the-kernel-until-it-completes`,
`a-byte-buffer-has-the-alignment-of-a-byte`.

### The Java set

All 20 Java rules are included, and they are the **language** discipline rather than
performance advice — the split is deliberate and is described below. Values and
contracts: `null-is-not-a-value` (absence stated in the type, never done by a
reference), `equality-is-one-contract` (equals and hashCode as one decision, and a
mutable key is lost inside its own map), `identity-is-not-equality-for-boxes` (`==`
right up to 127, then silently wrong). Structure: `seal-the-alternatives` (a closed set
is a sealed hierarchy matched exhaustively, never a `default` arm),
`design-for-inheritance-or-forbid-it`, `no-reference-to-internals-escapes` (`final`
freezes the reference, not the object). Concurrency and lifetime:
`publish-safely-or-not-at-all` (the JMM — a reader can see a non-null reference to a
half-built object), `close-what-you-open`, `a-view-is-not-a-copy`. And the three that
catch a language feature behaving as a second constructor or a hidden cost:
`serializable-is-a-second-constructor`, `exceptions-name-what-failed`,
`a-wrapper-type-is-not-free-here`, and
`a-speculated-path-deoptimises-when-the-input-changes` (the JIT compiles a bet about
your code and settles it at the moment the bet stops being true — so the worst latency
lands on the least ordinary input).

That last one exists because the corpus itself creates the hazard: `newtype-liberally`
argues a newtype is ordinarily zero-cost, which is true in Rust by construction and true
in Java only when escape analysis agrees. It keeps the design argument and refuses the
cost argument.

Added 2026-12-23, from bugs that other projects fixed: `a-case-change-names-its-locale`,
`a-map-function-leaves-the-map-alone`, `a-permit-is-given-back-once-on-every-path`,
`a-repeating-task-catches-its-own-errors`, `an-interrupt-is-passed-on`, `elapsed-time-is-a-nanotime-difference`.

Added 2026-12-23, from bugs that other projects fixed: `an-int-sum-wraps-without-a-word`.

### The Python set

All 25 Python rules are included, and like the Java set they are the **language**
discipline. Python has no compiler to refuse a wrong program, so one rule installs the
substitute and the type-driven rules lean on it: `a-type-hint-is-checked-or-it-is-a-comment`
(a strict checker in the gate, or the annotation is documentation),
`a-value-type-is-frozen-and-validated` (a frozen dataclass that raises in its constructor,
never `assert`, which `-O` removes), `a-match-ends-in-assert-never` (a new enum member is a
type error in every `match` that forgot it). Evaluation and aliasing:
`a-default-argument-is-evaluated-once`, `a-closure-binds-the-name-not-the-value`,
`a-copy-is-one-level-deep`, `an-iterator-is-consumed-once` (the second pass is an empty
loop, not an error), `truthiness-is-not-presence`. Failure and lifetime:
`catch-only-what-you-can-handle` (a bare `except` also catches task cancellation),
`a-with-block-owns-the-resource`. Concurrency: `a-coroutine-never-blocks-the-loop`,
`every-task-has-an-owner`, `a-cancelled-await-leaves-shared-state-whole`,
`the-gil-is-not-a-lock`. And three where the standard
library's default is the trap: `open-names-its-encoding` (the locale decides, and on
Windows that is not UTF-8), `a-datetime-carries-its-zone`, and
`subprocess-run-checks-its-exit` (a failed command returns normally). Most bodies name the
ruff rule or checker setting that could hold them mechanically.

Added 2026-12-23, from bugs that other projects fixed: `a-cached-method-keeps-its-instance`,
`a-forked-child-has-locks-and-no-threads`, `a-kept-exception-keeps-its-frames`, `a-string-is-a-list-of-letters`,
`an-exception-survives-pickling`, `close-an-async-generator-with-aclosing`.

Added 2026-12-23, from bugs that other projects fixed: `a-bool-passes-as-an-int`,
`an-operator-returns-notimplemented`.

### The PyO3 set

All 13 are included: the boundary where a Rust extension is called from Python. Each declares
`applies_to = ["rust", "python"]`, and like `low-latency` the home is not a language, so it
loads by description rather than by file type. Failure: `a-panic-never-crosses-into-python`
(a panic arrives as `PanicException`, a `BaseException` that `except Exception` does not
catch), `a-rust-error-maps-to-a-python-exception-type`. Shape and cost:
`parse-python-input-at-the-pyo3-boundary` (the core never imports `pyo3`),
`a-boundary-crossing-is-not-free`. The interpreter as a lock:
`detach-from-the-interpreter-for-long-rust-work`, `never-block-on-a-rust-lock-while-attached`
(the `OnceLock` deadlock PyO3's FAQ names). Classes: `a-pyclass-borrow-is-checked-at-runtime`
(`&mut self` is a RefCell check, not a proof), `a-pyclass-holding-python-objects-traverses-them`.
Delivery: `ship-type-stubs-with-the-extension`, `test-the-extension-through-python`. API names
are PyO3 0.26+ (`attach`/`detach`), checked against the 0.30.1 documentation.

Added 2026-12-23, from bugs that other projects fixed: `a-long-rust-call-answers-ctrl-c`,
`a-pyclass-says-how-it-pickles`, `a-rust-thread-pool-does-not-survive-a-fork`.

### The TypeScript set

All 10 are included, and like the other language sets they are the language discipline,
not style. The first rule is the one the rest depend on:
`a-bundler-strips-types-it-never-checks` (esbuild, swc, Vite, Bun and tsx erase types
without checking, so `tsc --noEmit` in strict mode is a separate gate stage). The type
discipline: `any-as-and-bang-switch-the-checker-off`, `a-response-is-unknown-until-parsed`
(`JSON.parse` returns `any`, so a typed declaration is an unchecked claim; derive the type
from a schema), `a-discriminated-union-ends-in-never`, `brand-a-domain-identifier` (structural
typing makes a type alias protect nothing). The runtime semantics the checker does not see are in
the JavaScript set. Delivery: `test-the-javascript-you-ship`. Most bodies name the
`typescript-eslint` rule that holds them mechanically.

Added 2026-12-23, from bugs that other projects fixed: `a-declaration-depends-on-what-it-names`,
`a-type-over-a-union-says-if-it-distributes`, `an-optional-property-says-if-undefined-fits`,
`each-export-names-its-types`.

### The Go set

All 33 are included. The first is the one the rest depend on:
`the-go-compiler-is-not-the-whole-checker` (a clean `go build` accepts ignored errors, copied
locks and data races, so `go vet`, `staticcheck`, `errcheck` and `go test -race` are gate
stages). Errors and types: `every-error-is-checked-and-wrapped`,
`a-nil-pointer-in-an-interface-is-not-nil`, `a-zero-value-is-a-state`,
`an-iota-constant-is-not-a-closed-set` (Go has no closed enum, so exhaustiveness is a linter's
job), `decoded-json-is-not-validated`, `an-integer-conversion-wraps-silently`,
`an-announced-length-is-a-claim`. Concurrency:
`every-goroutine-has-a-way-to-stop`, `a-context-is-passed-and-honoured`,
`shared-state-is-locked-or-owned`, `only-the-sender-closes-a-channel`. Failure:
`a-failed-step-releases-what-came-before`. Language semantics:
`a-slice-shares-its-backing-array`, `a-pooled-buffer-is-not-yours-after-put`, `the-go-directive-decides-loop-semantics` (per-iteration
loop variables apply only from `go 1.22` in go.mod), `defer-runs-when-the-function-returns`,
`a-panic-stays-inside-its-package`. Services: `an-http-call-has-a-timeout-and-closes-its-body`.
Most bodies name the `go vet` analyzer or golangci-lint linter that holds them mechanically.

Added 2026-12-23, from bugs that other projects fixed: `a-loop-that-ends-is-asked-why`,
`a-second-try-needs-a-new-body`, `a-wrapped-writer-keeps-its-abilities`, `an-error-answer-ends-the-handler`.

Added 2026-12-23, from bugs that other projects fixed: `a-duration-keeps-its-unit`,
`a-loop-exit-names-what-it-leaves`, `a-time-is-compared-with-equal`, `a-trim-takes-a-set-of-characters`,
`an-empty-string-splits-into-one-element`, `filepath-is-for-this-machine-only`, `a-fatal-log-runs-no-defer`,
`a-retry-limit-counts-retries`, `a-started-process-is-waited-for`, `an-address-is-joined-by-the-library`.

### The Rattle set

All 17 are included, written from the documentation in `anthropics/rattle` at commit `3237c14`,
its initial release. Rattle is a research preview, so the set describes one commit. Start with
`a-rattle-name-is-copied-not-guessed` (no assistant knows the language from training) and
`rattle-is-a-research-preview` (pin the commit, and keep it out of production). What a proof
claims: `only-a-program-build-gives-a-verdict`, `proved-safe-is-not-proved-correct`,
`a-verdict-bounds-no-stack-or-time`, `a-verdict-is-of-the-sources-it-read`,
`a-foreign-contract-is-an-axiom`. Contracts: `a-proof-never-weakens-the-claim`,
`break-the-body-to-test-the-contract`, `a-name-in-a-clause-pattern-binds` (`Some LIMIT` matches
any `Some`), `a-clause-is-antt-not-rust`, `a-fact-crosses-a-call-only-if-stated`. The language:
`an-operator-is-an-obligation-not-a-check` (an unproved build has no bounds check),
`a-value-is-linear-until-it-is-drop`, `a-rattle-panic-runs-no-destructor`,
`the-rust-dialect-is-not-rust`. Order of work: `settle-the-design-before-proving`.

### The JavaScript set

All 28 are included, and a TypeScript project needs them too. Nine came from the TypeScript set on
2026-12-21: `every-promise-is-awaited-or-handled`, `nullish-is-not-falsy`,
`readonly-is-a-compile-time-promise`, `a-number-is-not-an-integer` (IDs above 2^53 round silently),
`a-caught-value-is-unknown`, `a-date-string-says-its-zone`, `sort-takes-a-comparator`
(`[10, 9, 1].sort()` is `[1, 10, 9]`), `a-method-passed-is-unbound` and `a-dictionary-is-a-map`
(prototype pollution). The behaviours the other 18 quote were run on Node 24 first, and
`text-never-becomes-html` in Edge 159. Start with `plain-javascript-can-be-type-checked`. The one thread: `a-long-task-blocks-every-other`,
`a-regex-can-take-exponential-time`, `state-read-before-an-await-is-stale-after-it`,
`a-delay-is-a-minimum-and-has-a-ceiling`. Failures that say nothing:
`a-fetch-resolves-on-an-error-status`, `an-error-event-needs-a-listener`,
`json-drops-what-it-cannot-say`, `an-import-cycle-reads-a-name-too-early`,
`a-listener-is-removed-by-its-owner`, `a-callback-you-were-given-can-throw`. The language: `a-binding-is-const-and-never-var`,
`a-callback-receives-more-than-you-named`, `an-array-is-walked-with-for-of`,
`a-global-regex-keeps-its-place`, `a-string-is-counted-in-code-units`. Security:
`text-never-becomes-html`, `an-install-runs-other-peoples-code`.

Added 2026-12-23, from bugs that other projects fixed: `a-key-press-may-belong-to-the-input-method`.

### The shell set

All 28 are included. Each names a mistake that usually exits 0, and each was reproduced on bash 5.2
before it was written down. Start with `shell-stays-small-and-checked` (ShellCheck in the gate, and
when to stop using shell) and `errexit-is-off-inside-a-condition` (`set -e` is not error handling).
Lost statuses: `a-function-returns-its-last-commands-status`, `a-pipeline-reports-its-last-command` (and why `pipefail` breaks `grep -q`),
`a-declaration-hides-its-commands-exit`, `a-process-substitution-loses-its-exit`,
`a-piped-loop-runs-in-a-subshell`, `a-loop-over-nothing-is-not-a-pass`. Wrong files:
`quote-every-expansion`, `a-failed-cd-stops-the-script`, `a-destructive-path-is-proved-non-empty`,
`an-unmatched-glob-is-its-own-text`, `a-filename-can-be-anything`,
`a-redirect-empties-its-target-first`, `cleanup-lives-in-an-exit-trap`. The rest:
`a-command-in-a-loop-eats-its-input`, `a-test-operator-is-not-arithmetic`,
`the-shebang-names-the-shell-it-needs`, `never-build-a-command-from-text`.

Added 2026-12-23, from bugs that other projects fixed: `a-lock-is-taken-in-one-step`,
`a-sourced-file-runs-in-the-callers-shell`, `a-temporary-path-is-private`,
`a-tools-output-depends-on-the-locale`, `a-value-in-a-pattern-is-a-pattern`, `a-value-is-printed-with-printf`,
`curl-calls-an-error-page-a-success`.

Added 2026-12-23, from bugs that other projects fixed: `a-tool-has-many-authors`, `uname-names-the-kernel`.

### The SQL set

All 23 are included. 17 were reproduced on SQLite 3.45; `a-schema-change-takes-a-lock` is about
PostgreSQL and was read, not run. Values and nulls: `a-value-is-bound-never-spliced`,
`not-in-with-a-null-matches-nothing`, `a-constraint-admits-null`,
`an-aggregate-over-nothing-is-null`. Queries: `a-join-multiplies-before-it-sums`,
`an-outer-join-is-undone-by-where`, `rows-have-no-order-unless-asked`,
`an-index-is-used-only-if-the-plan-says-so`. Writes: `a-write-checks-how-many-rows-it-changed`,
`replace-is-a-delete`, `a-read-then-write-is-one-transaction`,
`a-write-transaction-says-so-at-the-start`. SQLite's defaults:
`a-foreign-key-is-checked-only-if-switched-on`, `a-column-type-is-a-hint-unless-strict`.
Migrations: `a-migration-runs-whole-or-not-at-all`, `a-migration-is-tested-on-old-data`,
`a-table-rebuild-can-delete-the-children`, `a-schema-change-takes-a-lock`.

Added 2026-12-23, from bugs that other projects fixed: `a-statement-has-a-limit-on-its-parameters`,
`postgres-text-refuses-the-nul`, `rows-are-locked-in-one-order`.

Added 2026-12-23, from bugs that other projects fixed: `a-long-name-is-cut-without-an-error`,
`search-text-is-escaped-for-like`.

### The HTML and CSS set

All 15 are included. What they say about a browser was run in Edge 159, and what they say about people comes
from WCAG 2.2: `a-control-is-a-native-element`, `every-field-has-a-label`, `an-image-says-what-it-is-for`,
`a-page-starts-with-five-lines`, `headings-and-landmarks-are-the-outline`,
`colour-is-never-the-only-signal`, `focus-is-seen-and-comes-back`, `a-layout-holds-at-320-pixels`,
`specificity-stays-flat-with-layers`, `a-page-follows-the-readers-settings`,
`a-page-states-what-it-may-load`, `a-table-holds-data-and-names-its-headers`.

Added 2026-12-23, from bugs that other projects fixed: `an-id-names-one-element-that-exists`.

Added 2026-12-23, from bugs that other projects fixed: `a-layout-follows-the-text-direction`,
`focus-moves-out-before-a-part-is-hidden`.

### The IAM set

All 24 are included. Like `low-latency` this is a **discipline** domain, so it loads by
description rather than by file type. Workload identity: `a-workload-holds-no-stored-key`
(CI, Kubernetes and VMs authenticate by the identity their platform attests, exchanged for a
short-lived credential) and `a-federated-trust-pins-the-subject` (a shared OIDC issuer is
genuine for every tenant, so issuer, audience *and* an exact, immutable subject), with
`a-token-is-verified-not-decoded` and `a-credential-expires-and-has-an-owner` for what cannot
federate. FIDO2: `phishing-resistant-means-origin-bound` (push, TOTP and SMS are relayable;
synced versus device-bound passkeys by assurance level),
`a-webauthn-ceremony-is-verified-server-side`, `a-passkey-is-two-factors-only-with-uv` and
`recovery-is-the-weakest-authenticator`. Authorization: `a-grant-is-derived-from-use`,
`authorization-is-per-object-and-fails-closed`, `a-principal-is-one-human-or-one-workload`,
`standing-privilege-is-elevation-that-expires`, `a-grant-ends-when-its-reason-ends`. Protocol
and process: `an-oauth-client-uses-pkce-and-exact-redirects`, `a-one-time-code-is-spent-in-one-step`,
`an-iam-change-is-reviewed-as-code`. Each names the standard it was written from in `source`.

Added 2026-12-23, from bugs that other projects fixed: `a-secret-is-compared-in-constant-time`,
`a-sign-in-starts-a-new-session`, `an-email-address-is-not-an-identity`.

Added 2026-12-23, from bugs that other projects fixed: `a-disabled-account-loses-its-sessions-and-tokens`,
`a-forks-code-never-runs-with-your-secrets`, `an-answer-does-not-say-who-has-an-account`,
`an-ldap-bind-needs-a-password`, `text-in-an-ldap-filter-is-escaped`.

### The low-latency set

All 17 are included. This is a **discipline** domain rather than a language one, so the
rules are written for whoever has a deadline — most declare `applies_to = ["rust",
"java"]`. Mechanism: `no-retry-loop-on-a-contended-path`,
`transient-state-is-not-a-terminal-state` and `no-stall-inside-a-publication-window` (the
two ends of a two-store publication window), `a-structure-keeps-the-regime-it-was-proved-under`,
`a-queue-without-a-bound-has-no-overload-behaviour`, `verify-ordering-on-the-weakest-target`,
`no-false-sharing-on-a-hot-line`. Memory and the machine: `no-allocation-on-the-hot-path`,
`allocated-is-not-resident`, `no-syscall-on-a-bounded-path`.

And three about instruments that report a **confidently wrong** number rather than a
visibly bad one, which is the group worth reading first: `no-coordinated-omission` (a
load generator that stalls with the system deletes exactly the worst latencies),
`profiler-samples-where-it-can-stop` (the sampler reports where it was permitted to stop,
so the hottest loop can be absent from its own profile), and
`a-measurement-matches-the-regime-it-reports` (stated in both directions — measuring cold
when production is warm, and discarding warm-up on a path that is always cold).

The two reasoning rules that predate the set, `answer-the-requirement-at-its-layer` and
`attack-the-design-in-a-second-pass`, sit above all of it.

## Install

**1. Find the path your Copilot actually reads — do not assume it.** In most
repositories it is:

```
<your-repo>/.github/copilot-instructions.md
```

which Copilot Chat and code completion read in VS Code, Visual Studio, JetBrains,
github.com and the CLI. It is not the only surface, and in a managed corporate
environment it is often not the available one. `.github/` may be owned by a repository
template or a CODEOWNERS entry that rejects new files; the local convention may be
path-scoped `*.instructions.md` files carrying an `applyTo:` header; VS Code can be
pointed at other folders through `chat.instructionsFilesLocations`; and a root
`AGENTS.md` is read by the coding agent. The prompt in the next section makes Copilot
establish which of these applies, and report back, before it moves anything.

**2. Confirm instruction files are enabled.** In VS Code the setting is
`github.copilot.chat.codeGeneration.useInstructionFiles`. A managed or enterprise
profile can pin it off, in which case nothing you do to the file will have any effect —
check this before debugging anything else.

**3. Commit it.** Repository custom instructions apply to everyone working in the
repository, which is the point; a file left uncommitted helps only you.

## Letting Copilot do the install

Into a repository whose layout you already know, copying one file by hand is faster and
cannot go wrong. Use the prompt when you do **not** know the layout — an unfamiliar
repository, or an employer with its own folder schema — because it makes Copilot find
the reader before it creates the file, and stop rather than guess. "Put it where it
should go" is not something it can infer.

```
You are installing a generated instruction file into this repository. It is a build
artifact from another project: copy it, never rewrite it.

STEP 1 — Before moving anything, tell me where instructions actually load from here.
Report each of these, and write "unknown" rather than guessing:
  - which Copilot client this is (VS Code, Visual Studio, JetBrains, github.com, CLI)
    and its version;
  - which of these this workspace already uses: .github/copilot-instructions.md; any
    *.instructions.md file, under .github/instructions/ or anywhere else; a root or
    nested AGENTS.md; instruction paths set in workspace or user settings
    (github.copilot.chat.codeGeneration.instructions,
    github.copilot.chat.codeGeneration.useInstructionFiles,
    chat.instructionsFilesLocations);
  - whether .github/ in this repo is constrained — a CODEOWNERS entry, a repository
    template, or a CI check that fails on unexpected files there.

STEP 2 — Propose ONE target path and wait for my yes. Name the single file path you
would create and one sentence saying what will read it. If this repository already has
a repository-wide instructions file, do not touch it: report its path and line count
and stop, so I decide whether to merge or to scope this one to a subdirectory. If
nothing here establishes a convention, say so and propose your client's documented
default — do not invent a folder.

STEP 3 — Copy, do not author. Place copilot-instructions.md at the agreed path byte for
byte. Do not reformat, reflow, re-order, summarise, rewrite in your own words, split it
across files, or drop the HTML comment on the last line — that comment carries a hash of
the body, and any edit makes the next regeneration a conflict and is silently reverted.
Add front-matter (applyTo:) only if the agreed path is a path-scoped *.instructions.md
file, and only that one key.

STEP 4 — Report the final path, the line count (expected: 16211), and confirm that no
other file was created or modified.
```

The expected line count belongs in the prompt because it is the one check the person
pasting it can make without reading the file: 16211 for this pack. A single-home build is
shorter — 1238 for `global` alone, 748 for `domain-rust` alone — so correct the number if
you narrowed the set (see *Eight rules are about other repositories*, below). Every figure
in this paragraph and in the prompt is read back by `tests/pack_counts.rs`, the single-home
ones by building that home alone.

## Confirming it loaded

Do not treat file placement as proof, and do not ask the agent that just placed it — the
file is in its context either way. In a **fresh chat**, ask something only these rules
answer:

> What does R:parse-wide-then-range-check require, and how does it differ from
> R:parse-dont-validate?

A correct answer distinguishes parsing into a type wide enough to *represent* the
out-of-range value from minting the narrow witness at the boundary. In VS Code the reply
also shows a **References** chip naming `copilot-instructions.md`. A generic answer with
no reference chip means the file is not loaded, and the `useInstructionFiles` setting in
step 2 above is the first place to look.

## Three things to know

**Do not hand-edit the instruction file.** It ends with a
`<!-- relearn:generated … sha256=… -->` trailer. The generator refuses to overwrite a
file whose hash does not match, so an edit here turns the next regeneration into a
conflict, and the edit itself is invisible to the rule library — it will be silently
reverted the next time anyone rebuilds. Change the rule in `rules/<tag>.md`, rebuild,
re-copy.

**Some rules describe an enforcement that does not exist outside this project.** Eight
rules are marked *graduated* as of 2026-09-12, and each says its guarantee has moved to
a stronger control — a write-time hook in the rule author's own agent configuration, or
a test or gate inside another of their repositories. In any other environment that
control does not exist, and the note reads as a reason to relax an instruction which is
in fact the only thing enforcing the rule. Treat every graduated rule as fully active
unless you have installed equivalent tooling. Find them with

```bash
grep -n 'Also enforced by' .github/copilot-instructions.md
```

rather than trusting this paragraph to have kept count.

**Eight rules are about other repositories.** `R:generate-guards-unversioned`,
`R:order-by-explicit-rank` and `R:a-rule-is-example-actions-and-check` are homed in `project-relearn`; `R:no-secrets-in-config-repo`
and `R:verify-tracked-after-move` in `project-stochos-lab`; `R:role-is-an-edge-property`,
`R:seeded-data-needs-a-migration` and `R:verify-the-glyph-exists` in
`project-design-architecture-tool`. They are sound rules and harmless to carry, but they
were written about those codebases. To emit a set without them, build one home at a time
from the repository root:

```bash
cargo run -- build --targets copilot --home global      --out <dir>
cargo run -- build --targets copilot --home domain-rust --out <dir>
```

Concatenate the two results and drop the second `# Copilot instructions` heading.

## Regenerating this pack

From the repository root:

```bash
cargo run -- build  --targets copilot --out copilot-pack   # rewrite it
cargo run -- verify --targets copilot --out copilot-pack   # prove it is in sync
```

The repository's local gate (`scripts/check.sh`, run on every push) runs the `verify`
line, so a rule change that is not rebuilt into this pack fails the push rather than
shipping a stale instruction file. This README is hand-authored and
sits outside that check — see the note under the table at the top.

Added 2026-12-23, from bugs that other projects fixed: `a-cpu-number-is-not-below-the-cpu-count`,
`a-sleeper-looks-again-after-it-says-it-sleeps`.
