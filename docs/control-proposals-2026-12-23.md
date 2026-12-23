# A stronger control for each rule: proposals, 2026-12-23

*A dated snapshot. It states its own numbers; nothing else quotes them. No rule's status has changed. The
decisions are George's.*

The question for each rule was: what is the strongest thing that could hold it, so that nobody has to
remember it? The order of strength is a type, the compiler, a lint, a property test, a test, a detector, and
last the text of the rule.

| Covers | Rows |
|---|---|
| the whole rule | 77 |
| a part, with the rest named | 293 |
| nothing stronger than the text | 31 |

A rule can have two rows, because two of the seven reviews looked at the low-latency and Rust rules.

**"Ran" means** that the control was tried on a case it must report and a case it must accept. **"Read" means**
that it was only read about, and it must be tried before anyone relies on it. The rows were written by
seven separate reviews and are proposals, not verdicts. "Whole" is each review's own judgement; the column
"Still open" says what it left out, and in some rows that is more than a detail.

## How to use this

- **A control for one language belongs in the repository that has code in it.** Put the lint or the compiler
  flag there. This repository holds Rust, shell and Markdown only.
- **Accepting a row for a rule's `status`** also needs an entry in `controls.toml` that says where the control
  lives. `relearn controls` then checks that it is there.
- **Start with the lints and the compiler flags.** They are one line each, and most are off by default.

## Proposals that cover a whole rule

### Global, shared state, agent tooling, disclosure and the project homes

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-worker-that-stops-tells-its-waiters` | type | Reply&lt;T> that answers by being dropped; std and tokio oneshot already do this. Go: Work() with a deferred answer and handle that returns its result | a handle that is kept or leaked, a worker that hangs: the waiter's time limit reports StillHeld. panic=abort | ran |
| `a-check-before-the-lock-is-made-again-inside` | type | OnceMap: get_or_insert_with is the only way in, remove takes a Ticket and not a key; loom | state outside the process, where the check belongs in the UPDATE or in mkdir | ran |
| `a-wait-is-capped-before-it-grows` | property | Delay with a private field, made only by Backoff; law: delay == min(first*2^n, cap) in big numbers | a TTL from outside, which needs its own parser | ran |
| `a-file-is-on-disk-before-its-name-points-to-it` | type | Staged -> Synced -> Published; the marker takes &Published | code that calls fs::rename itself: clippy disallowed-methods on std::fs::rename; no power cut was made | ran |
| `case-collision` | detector | hook no-case-collision, installed | - | read |
| `generate-guards-unversioned` | type | write only through a function that takes a proof that the marker was read (fsio witnesses) | generators outside relearn | read |
| `role-is-an-edge-property` | test | the two tests it names, graduated | - | read |
| `seeded-data-needs-a-migration` | test | the test it names, graduated | - | read |
| `verify-the-glyph-exists` | test | the test and gate it names, graduated | - | read |

### Go, tokio and Rust

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `an-iota-constant-is-not-a-closed-set` | lint | exhaustive with default-signifies-exhaustive false; gochecksumtype with //sumtype:decl | State(42) from outside stays the parse function's work | ran |
| `the-go-directive-decides-loop-semantics` | compiler | go 1.22 or later in go.mod; below that vet loopclosure reports it | nothing at 1.22 and up | ran |
| `an-error-answer-ends-the-handler` | type | type Handler func(w, r) error with one ServeHTTP that writes; errcheck; forbidigo on http.Error | a handler that calls w.WriteHeader itself | ran |
| `a-loop-that-ends-is-asked-why` | lint | rowserrcheck; x/tools scannererr and sqlrowserr (in vet from Go 1.28) | a Scanner handed to another function | ran |
| `an-interval-catches-up-in-a-burst` | lint | disallowed-methods tokio::time::interval, and one constructor that takes the behaviour | which behaviour is right | ran |
| `must-use-on-consequential-returns` | compiler | #[must_use] on the type and unused_must_use = deny; clippy::must_use_candidate (pedantic) names functions without it | let _ = f() is clippy::let_underscore_must_use | ran |
| `no-anyhow-in-libraries` | lint | disallowed-types anyhow::Error AND anyhow::Result: the alias needs its own line | binaries need their own clippy.toml | ran |
| `no-let-underscore-on-a-local` | lint | clippy::let_underscore_untyped (restriction) | let _: T = x stays allowed, and visible | ran |
| `no-unwrap-in-production` | lint | clippy::unwrap_used, expect_used (restriction), allow-unwrap-in-tests | quality of the expect text | ran |
| `seal-closed-trait-sets` | type | private::Sealed supertrait: E0277 outside | noticing that a new trait is closed | ran |
| `typestate-builder-for-required-fields` | type | impl ServerBuilder&lt;Present> { build }: E0599 | nothing once built this way | ran |
| `typestate-for-protocols` | type | consuming transitions: E0599 and E0382 | nothing once built this way | ran |
| `each-feature-builds-alone` | compiler | cargo hack check --each-feature --no-dev-deps --keep-going; unexpected_cfgs = deny | pairs of features: --feature-powerset --depth 2 | ran |
| `a-path-is-not-a-string` | lint | disallowed-methods Path::to_str, to_string_lossy, env::args, env::vars | display() given to a program | ran |
| `a-canonical-path-is-for-comparing` | lint | disallowed-methods Path::canonicalize, fs::canonicalize | whether the one allowed place compares both sides | ran |

### eBPF, kernel modules, unsafe Rust and low latency

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-bounds-check-is-on-the-register-it-guards` | test | load each object with veristat or load.c on the oldest and newest kernel, with -mcpu pinned | only the kernels and clang versions in the matrix | ran |
| `a-bpf-loader-holds-cap-bpf-not-root` | test | run the loader as an ordinary uid with the two ambient capabilities; systemd AmbientCapabilities + CapabilityBoundingSet | whether the program itself reads more than it needs | ran |
| `a-bpf-program-loads-on-every-kernel-it-ships-to` | test | boot matrix in qemu, one VM per kernel | kernels not in the list; other architectures | ran |
| `a-module-is-built-by-its-target-kernels-tree` | test | vermagic: insmod refuses; modinfo -F vermagic compared with the target in the gate | a kernel that is not in the release list | read |
| `a-module-is-signed-for-the-kernel-that-enforces-it` | test | load the shipped .ko in a VM booted with module.sig_enforce=1 | a different key set on the real machine | ran |
| `a-module-is-tested-on-a-debug-kernel` | detector | gate greps the .config of the test kernel for the four options, and the log for BUG:, WARNING:, KASAN | paths that no test runs | ran |
| `an-allocation-from-a-count-uses-the-checked-helpers` | lint | Coccinelle open_multiply.cocci; kmalloc_objs in a 7.0 tree carries the type | a size computed on an earlier line | ran |
| `an-in-kernel-api-is-checked-per-release` | test | build matrix, one kernel tree per release, W=1 -Werror | an API that keeps its type and changes its meaning | read |
| `a-handle-closes-itself` | type | std::os::fd::OwnedFd / OwnedHandle returned by the one wrapper; raw calls in clippy disallowed-methods | the failure value of each function | ran |
| `unsafe-code-runs-under-miri` | detector | gate: a crate with `unsafe` has a cargo miri test step | blocks that no test reaches | read |
| `a-structure-keeps-the-regime-it-was-proved-under` | type | Consumer without Clone and Sync, pop(&mut self); trybuild case | Java and C | ran |
| `allocated-is-not-resident` | test | getrusage(RUSAGE_THREAD).ru_minflt over the path is 0 | a page taken back later, unless mlockall | ran |
| `no-allocation-on-the-hot-path` | test | a global allocator that counts on a thread marked hot, assert 0 | a branch that the test does not take; C code that calls malloc itself | ran |
| `verify-ordering-on-the-weakest-target` | test | loom model of each pair; Miri reports the data race | structures too large for loom | ran |

### Java and the JVM side of low latency

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `seal-the-alternatives` | type | sealed interface + records + switch expression without default: javac refuses a missing case; house check DefaultOverClosedSet at ERROR; MissingCasesInEnumSwitch for old statements | only where the set was sealed at all: a type field with nullable columns is a design choice. DefaultOverClosedSet hit 97 times in 4 real projects, many on purpose | ran |
| `a-permit-is-given-back-once-on-every-path` | type | final class Permit implements AutoCloseable, private constructor, idempotent close(), @MustBeClosed take(); Error Prone MustBeClosed:ERROR; house check AcquireBeforeTry for bare Semaphore and Lock | WHOLE for a permit used in one block. One handed to another task still needs the catch around execute(); AcquireBeforeTry also reports a Semaphore used as a signal (3 in RxJava) | ran |
| `a-case-change-names-its-locale` | lint | Error Prone StringCaseLocaleUsage:ERROR + DefaultLocale:ERROR | WHOLE for the missing locale. It cannot tell a wrong one (the user's locale on a header) | ran |

### Python and PyO3

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-closure-binds-the-name-not-the-value` | lint | ruff B023 | a loop variable captured in a def made by a helper called in the loop is not a mistake; nothing known missed | ran |
| `a-default-argument-is-evaluated-once` | lint | ruff B006 B008 RUF009 RUF012 + dataclass refusal at run time | a type with an immutable-calls exemption in the config | ran |
| `open-names-its-encoding` | lint | ruff PLW1514 with preview=true; python -X warn_default_encoding -W error::EncodingWarning for subprocess | PLW1514 alone misses subprocess text=True; the warning needs the line to run | ran |
| `an-exception-survives-pickling` | lint | flake8-bugbear B042 (not in ruff 0.17.8); property lost_by_pickling(e) | B042 also refuses a class whose __reduce__ is correct | ran |
| `a-panic-never-crosses-into-python` | lint | clippy unwrap_used expect_used panic indexing_slicing arithmetic_side_effects = deny in the binding crate + property never_panics | a panic inside a dependency: only the property finds it | ran |

### Shell, SQL and Rattle

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-declaration-hides-its-commands-exit` | lint | ShellCheck SC2155 (default) + SC2312 (enable=check-extra-masked-returns) | an empty result with status 0 | ran |
| `a-process-substitution-loses-its-exit` | lint | ShellCheck SC2312 (enable=check-extra-masked-returns) | also fires on the correct wait $! form, which needs a disable with a reason | ran |
| `errexit-is-off-inside-a-condition` | lint | ShellCheck SC2310 + SC2311 (enable=check-set-e-suppressed); shopt -s inherit_errexit for $( ) | functions sourced from a file ShellCheck cannot follow | ran |
| `quote-every-expansion` | lint | ShellCheck SC2086, SC2068, SC2207, SC2089, SC2090 (default), SC2248 (enable=quote-safe-variables) | a list kept in a string that is never expanded unquoted | ran |
| `a-column-type-is-a-hint-unless-strict` | test | the schema: STRICT; test: finding "not strict"; DbConfig SQLITE_DBCONFIG_DQS_DML and _DDL off in | dates, booleans and decimals inside TEXT or INTEGER | ran |
| `a-foreign-key-is-checked-only-if-switched-on` | type | a Db type with a private Connection whose only constructor sets the pragma and reads it back | other programs and the sqlite3 shell on the same file | ran |
| `a-table-rebuild-can-delete-the-children` | test | migration test that counts the rows of every table before and after | tables empty in the test database | ran |
| `a-value-is-bound-never-spliced` | type | sqlx 0.9: query() takes &'static str, a String is error E0277 unless wrapped in AssertSqlSafe; elsewhere a wrapper that takes &'static str | ORDER BY ?; % in LIKE; AssertSqlSafe, which has a name to search for; Box::leak | ran |
| `a-write-checks-how-many-rows-it-changed` | type | #[must_use] struct Changed(usize) with exactly(n), and #![deny(unused_must_use)] | let _ = and any() | ran |
| `replace-is-a-delete` | detector | INSERT OR REPLACE \| OR IGNORE \| REPLACE INTO | SQL built by an ORM; MySQL ON DUPLICATE KEY | ran |
| `a-fact-crosses-a-call-only-if-stated` | compiler | the Rattle verifier: the goal stays open | - | ran |
| `a-value-is-linear-until-it-is-drop` | type | the Rattle verifier: a lost linear value is an error | a Drop derived where an obligation was meant | ran |
| `a-lock-is-taken-in-one-step` | test | start ten at once, count one winner | the stale lock of a crashed run, unless flock holds it | ran |
| `a-statement-has-a-limit-on-its-parameters` | test | call each list query with 70,000 ids | lists nobody listed | ran |
| `postgres-text-refuses-the-nul` | type | a DbText type whose only constructor refuses or removes U+0000 | text sent past the type | read |

### HTTP, IAM, HTML, JavaScript and TypeScript

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-binding-is-const-and-never-var` | lint | eslint no-var, prefer-const; tsc allowUnreachableCode:false for the return newline | an assignment to an undeclared name in a sloppy script (modules and tsc refuse it) | ran |
| `a-fetch-resolves-on-an-error-status` | lint | no-restricted-globals fetch, with one wrapper that checks ok and takes a signal | the wrapper itself (one test); a second HTTP library (no-restricted-imports) | ran |
| `a-method-passed-is-unbound` | lint | @typescript-eslint/unbound-method | methods typed any; needs type information | ran |
| `an-import-cycle-reads-a-name-too-early` | lint | import-x/no-cycle with createNodeResolver extensionAlias .js->.ts | import() and require; without the resolver setting it reports nothing for .js imports of .ts files | ran |
| `nullish-is-not-falsy` | lint | @typescript-eslint/prefer-nullish-coalescing; strict-boolean-expressions {allowString:false,allowNumber:false,allowNullableObject:false}; eqeqeq | a place where \|\| is meant (a disable comment with its reason) | ran |
| `plain-javascript-can-be-type-checked` | compiler | tsc checkJs + noEmit in the gate | no more than tsc sees; strict must be on | ran |
| `a-bundler-strips-types-it-never-checks` | compiler | tsc --noEmit with strict, noUncheckedIndexedAccess, exactOptionalPropertyTypes; @typescript-eslint/ban-ts-comment | somebody must keep the command in the gate | ran |
| `a-response-is-unknown-until-parsed` | lint | @typescript-eslint/no-unsafe-assignment, no-unsafe-type-assertion; n/no-process-env; a schema | a schema that is wrong; drivers that declare a type they do not check | ran |
| `any-as-and-bang-switch-the-checker-off` | lint | @typescript-eslint/no-explicit-any, no-unsafe-*, no-non-null-assertion, no-unsafe-type-assertion | nothing but the disable comments | ran |
| `a-layout-holds-at-320-pixels` | test | a browser test at 320 px: no element wider than the viewport | pages the test does not open | ran |
| `a-request-is-parsed-before-the-handler` | type | extractor types with private fields; serde deny_unknown_fields | a handler that takes Value, String or the raw Request | ran |
| `a-signed-in-user-is-a-type` | type | SignedIn: private field, made only by FromRequestParts; the route-list test for 401 | a query that does not ask for a SignedIn | ran |
| `a-one-time-code-is-spent-in-one-step` | type | SpentCode: made only by the winning write, consumed by Session::start; race test with 16 threads | the atomicity of the write itself, which the race test holds | ran |
| `a-return-address-is-parsed-before-it-is-followed` | type | SafeReturn brand, the only argument of redirectTo; fast-check over nasty strings | a redirect that does not use redirectTo (no-restricted-syntax on res.redirect) | ran |
| `a-local-server-checks-host-and-origin` | test | request with a foreign Host, a foreign Origin, and a WebSocket upgrade; expect refusals | a second listener without the test | ran |
| `a-sign-in-starts-a-new-session` | test | use the cookie from before the sign-in after it; expect nobody. In Rust, sign_in(self: Session&lt;Anonymous>) -> Session&lt;SignedIn> | a second way to sign in without the test | ran |

## Proposals that cover a part

### Global, shared state, agent tooling, disclosure and the project homes

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-state-is-recorded-before-it-is-announced` | type | Counted&lt;T>: only a counted item enters the pool, Drop lowers the count; loom checks every interleaving | a cancel, a wake or a channel send that does not go through such a type; languages without affine types | ran |
| `only-your-own-code-runs-under-a-lock` | type | EventLock::with(&mut LockKey, ..) + Listener with no public call: E0599 for a call under the lock, E0499 for a second lock | a blocking send or a foreign drop inside the closure (shown in a test); a plain Mutex beside it | ran |
| `an-argument-is-read-not-edited` | type | Rust: &T (E0594/E0596). TypeScript: Deep&lt;T> readonly parameter. JavaScript: ESLint no-param-reassign with props:true | TypeScript lets Object.assign and readonly-to-mutable properties through; ESLint found 2 of 6; Go has nothing: call twice and compare | ran |
| `design-types-first` | lint | gate:bool-parameter-lint-on (drafted) + clippy.toml max-fn-params-bools=0, max-struct-bools=1; the installed no-pub-fields and no-free-validator hooks | the order of work, raw u64 and String parameters. Both recurrences came from a test-first hook that is now retired | ran |
| `doc-currency` | test | gate doc-names-a-gone-path.sh: a document names a file that git history has and the tree has not. Else generate the text or run the sample | a file that is still there and behaves differently; tests/doc_samples.rs and pack_counts.rs are the pattern for those | ran |
| `measure-the-claim-not-a-subset` | detector | no-count-without-its-command (warn) on README and CLAUDE.md; best is a gate that owns the count | FEATURES.md, where the first incident was: the history there gave about 60 false alarms. A gate whose glob became too narrow | ran |
| `no-silent-spend` | test | settings permissions.ask on the named expensive commands and on Agent: the prompt is the fork, before the spend. For programs: refuse without --budget-usd | long messages, serial repairs, spending too little; anything not on the list | read |
| `prefer-by-construction` | detector | no-pair-held-by-comment (warn): "keep in sync with", "remember to update" | a pair that no comment admits, such as the sent()/push incident: there the control is one function (Counted, atomic_file) | ran |
| `repair-the-lying-artefact` | detector | no-unresolved-path-in-output (block): a script that prints target/release without asking cargo | every other false claim, so also the 2026-10-24 recurrence (an instruction file about the editor) | ran |
| `signal-needs-a-consequence` | test | gate unheld-recurrence-has-a-date.sh for the corpus; no-muted-gate (block) for a check followed by "or true" in CI and scripts | a log of another program that nobody reads; continue-on-error (752 uses in the sample, mostly right) | ran |
| `verify-through-production-path` | test | one test that starts the real start script; one open function that tests must also use; gate env-read-is-wired.sh for a project with one deployment | the gate sees the first incident's shape, and neither recurrence (a pragma per connection, a command handed to a person) | ran |
| `a-requirement-says-must` | test | tests/house_form.rs, as today | documents outside the corpus | read |
| `an-example-carries-the-claim` | test | run the examples: tests/doc_samples.rs is the pattern | whether the example shows the claim | read |
| `the-action-comes-before-the-reason` | test | tests/house_form.rs, bold action first, as today | prose outside a bullet | read |
| `an-ambiguous-write-target-is-a-question` | type | a write command that takes the target as a required argument with no default | the assistant's own choice of file | read |
| `claude-md-recreates-the-project` | test | doc-names-a-gone-path.sh for the paths; run the listed build commands in the gate | whether the reasons are there | ran |
| `definition-of-done-every-change` | test | pre-push gate, as today | the reading steps | read |
| `delegate-a-fan-out` | prose | the installed advisory hook counts listed errors | surfacing the choice | read |
| `detector-excludes-own-definitions` | test | relearn check's sweep over rule files and emitted files, as today | detectors written elsewhere | ran |
| `evidence-must-discriminate` | type | a Detector cannot be built without a hit and a clean fixture that ran, as today | evidence that is not a detector | ran |
| `features-ledger-names-its-artefact` | detector | ledger-entry-names-artefact, drafted and on hold | whether the artefact runs | read |
| `five-files-no-more` | detector | gate five-root-documents, wired | documents below the root | read |
| `guarantee-needs-a-reader` | test | tests/ledger.rs, as today; relearn controls | claims outside FEATURES.md | read |
| `make-illegal-states-unrepresentable` | type | per project; the six modules in are examples | raw primitives in signatures: no clippy lint reports them (a transfer(u64, u64, f64) passed) | ran |
| `money-is-not-a-float` | type | Money(i64) with a private field; clippy float_arithmetic; the script no-float-money.sh, as today | repositories that run none of them | read |
| `no-sentinel-values` | type | enum or Option; NoAnswer and Attempt limits in are examples | data that arrives with a sentinel | read |
| `no-stale-push-over-fresh` | test | git push --force-with-lease --force-if-includes, or a server rule against non-fast-forward | a copy that is not git | read |
| `no-weak-model-for-judgment` | detector | hook no-embedded-local-llm, installed | cheaper hosted models | read |
| `one-home-per-rule` | detector | gate one-home-paragraph, on hold | a paraphrase | read |
| `pin-eol-for-executable-text` | detector | gate executable-text-eol-pinned, wired | text with no shebang | read |
| `price-every-dependency` | test | tests/dependencies.rs, as today | other repositories, refused dependencies | read |
| `reconcile-wiring-at-start` | test | hook session-wiring-check, installed | other machines | read |
| `revision-integrity` | detector | hook no-count-in-heading, installed; add doc-names-a-gone-path.sh | antecedents, section references | ran |
| `source-practice-from-its-artefact` | type | source is a field of a codified rule, as today | whether the source was read | read |
| `verdict-survives-the-channel` | detector | hook gate-verdict-intact, installed: it stopped a piped cargo test in this session; add no-muted-gate | an edit that matched nothing | ran |
| `wired-artifact` | test | relearn controls, as today | artefacts that are not controls | read |
| `employer-identity-not-in-public-artefacts` | detector | no-banned-names.sh, wired | names not on the list | read |
| `names-travel-with-the-quote` | test | every_authored_field_that_travels_is_offered_to_the_scan, as today | names not on the list | read |
| `no-tool-attribution-in-public-artefacts` | detector | hook and commit-msg check, as today | clones without the hook | read |
| `report-the-hit-not-the-match` | detector | hook banned-name-in-output, installed | secrets not on the list. By type: a Match that has no Display | read |
| `repository-private-by-default` | detector | hook no-public-repo-create, installed; the account default on GitHub is stronger where it exists | the web page and the REST call | read |
| `a-rule-is-example-actions-and-check` | test | tests/house_form.rs, as today | whether the title is the claim | read |
| `order-by-explicit-rank` | type | Ord derived on an enum in rank order; no sort on the slug | sorts in shell scripts | read |
| `no-secrets-in-config-repo` | detector | gate listed-file-staged, wired | a secret inside a tracked file | read |
| `verify-tracked-after-move` | test | verify-deploy.sh in pre-push; doc-names-a-gone-path.sh found two names that a move left behind | pre-push leaves verify-deploy out on purpose | ran |

### Go, tokio and Rust

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-context-is-passed-and-honoured` | lint | vet lostcancel; noctx; contextcheck; containedctx; forbidigo on context.Background and TODO | a loop that never looks at ctx.Done; shared work on one caller's context; cleanup without a limit | ran |
| `a-failed-step-releases-what-came-before` | lint | bodyclose, sqlclosecheck for two kinds of resource; vet lostcancel | every other resource; order of release; unnamed result with defer | ran |
| `a-nil-pointer-in-an-interface-is-not-nil` | lint | staticcheck SA4023 (golangci default); govet nilness must be enabled | a function never compared in the analysed code, such as a library's | ran |
| `a-panic-stays-inside-its-package` | lint | forbidigo ^panic$; forcetypeassert or errcheck check-type-assertions | index, nil map and nil pointer panics; a worker without recover | ran |
| `a-pooled-buffer-is-not-yours-after-put` | test | go test -race with two users of the pool | a use after Put that no test runs | read |
| `a-slice-shares-its-backing-array` | property | testing/quick: spare capacity of the argument is unchanged; gocritic appendAssign | functions with no such test | ran |
| `a-zero-value-is-a-state` | type | struct with an unexported field and a constructor; staticcheck SA5000 and govet nilness for a nil map | T{} still compiles outside the package; a nil map from another function | ran |
| `an-announced-length-is-a-claim` | property | a FuzzX target plus a bound on MemStats.TotalAlloc; gosec G115 | a decoder without a fuzz target | ran |
| `an-http-call-has-a-timeout-and-closes-its-body` | lint | bodyclose; noctx; gosec G112 G114; forbidigo on http.Get, Post, DefaultClient, ListenAndServe | status not checked; http.Client{} without Timeout; unread rest over 256 KB | ran |
| `an-integer-conversion-wraps-silently` | lint | gosec G115; durationcheck | overflow in + and *; unsigned subtraction | ran |
| `decoded-json-is-not-validated` | type | one DecodeStrict(r, v interface{ Check() error }) | what Check leaves out; omitempty on a real zero | ran |
| `defer-runs-when-the-function-returns` | lint | gocritic deferInLoop, exitAfterDefer; vet defers | arguments read early, except time.Since | ran |
| `every-error-is-checked-and-wrapped` | lint | errcheck with check-blank true; errorlint; nilerr; govet shadow | wrapped without useful context; logged and returned; strings.Contains(err.Error(), ..) is found by nothing | ran |
| `every-goroutine-has-a-way-to-stop` | test | testing/synctest (fails on a goroutine left over); goleak.VerifyNone; vet waitgroup; SA2000 | code without such a test | ran |
| `only-the-sender-closes-a-channel` | type | give the reader &lt;-chan T: close on it does not compile | two senders: go test -race | read |
| `shared-state-is-locked-or-owned` | test | go test -race (needs cgo: run on Linux); vet copylocks | a race no test executes | ran |
| `the-go-compiler-is-not-the-whole-checker` | lint | in the gate | whether the gate runs it | ran |
| `a-second-try-needs-a-new-body` | test | httptest server that drops the first connection and compares bodies | retry code without that test | ran |
| `a-wrapped-writer-keeps-its-abilities` | test | http.NewResponseController(w).Flush() through the real chain returns nil | a wrapper outside the tested chain | ran |
| `a-dropped-future-stops-at-its-await` | test | cancel_everywhere: drop after 0, 1, 2 ... polls and check the invariant | futures without the test; state in another system | ran |
| `a-fan-out-has-a-limit` | lint | disallowed-methods futures::future::join_all, try_join_all | a loop of spawns; the size of the limit | ran |
| `a-lagging-receiver-is-not-a-closed-one` | test | test with a channel of capacity 1 | while let Ok(..) on a broadcast receiver: no lint exists | ran |
| `a-lock-is-hidden-behind-sync-methods` | type | wrapper with no guard in any signature; clippy::await_holding_lock (suspicious, on) | waking or dropping under the lock; re-entry | ran |
| `a-poll-keeps-the-latest-waker` | test | wakes_the_last_waker(future, event); loom for check and store | a hand-written poll without the test | ran |
| `a-spawned-task-has-an-owner` | lint | disallowed-methods tokio::spawn; clippy::let_underscore_future (suspicious, on) | whether the JoinSet is ever read | ran |
| `a-spawned-task-loses-its-context` | lint | clippy::await_holding_invalid_type with tracing Entered and EnteredSpan | a spawn without .instrument, unless the one allowed spawn function takes a Span | ran |
| `a-timer-in-a-select-loop-starts-again` | test | paused time: total time under a steady stream of messages | no lint exists | ran |
| `async-tests-run-on-paused-time` | lint | disallowed-methods std::thread::sleep, tokio::time::sleep in the tests' clippy.toml | real I/O under a paused clock | ran |
| `blocking-work-cannot-be-cancelled` | prose | tokio-console shows long polls in a running program | all of it before run time | read |
| `every-outside-wait-has-a-deadline` | lint | disallowed-methods reqwest::Client::new; paused-time test asserts the limit exactly | each other client; nested limits that add up | ran |
| `shutdown-waits-for-what-was-started` | test | start the binary, send SIGTERM, compare accepted with finished | everything without that test | ran |
| `a-comparator-is-a-total-order` | property | proptest law over three values; Score type that refuses NaN; clippy derive_ord_xor_partial_ord, derived_hash_with_manual_eq (correctness, on), non_canonical_partial_ord_impl (suspicious, on) | the lints do not see a sort_by closure, the property does | ran |
| `a-string-is-cut-at-a-char-boundary` | lint | clippy::string_slice (restriction); proptest on cuts | insert, split_at and drain with a bad position | ran |
| `async-all-the-way` | lint | clippy::await_holding_lock (on); disallowed-methods for block_on, thread::sleep, std::fs | CPU work; a blocking call inside a dependency | ran |
| `borrow-in-signatures` | lint | clippy::ptr_arg (style, on); needless_pass_by_value (pedantic) | a returned &String | ran |
| `bytes-from-outside-never-reach-a-panic` | lint | clippy::indexing_slicing, arithmetic_side_effects (restriction), fallible_impl_from (nursery), disallowed-methods Buf::get_*; every-prefix proptest | Vec::with_capacity(count); panics in dependencies: cargo fuzz | ran |
| `errors-name-what-failed` | lint | clippy::result_unit_err (style, on); map_err_ignore (restriction) | Result&lt;_, String> is silent; variants without values | ran |
| `justify-every-clone` | lint | clippy::redundant_clone (nursery), clone_on_ref_ptr (restriction) | the reason beside a clone | ran |
| `module-visibility-is-deliberate` | lint | rustc unreachable_pub (off by default) | reachable pub that nobody chose | ran |
| `newtype-liberally` | type | tuple struct with a private field: swapped units are E0308; clippy::fn_params_excessive_bools | whoever still writes f64 | ran |
| `parse-dont-validate` | type | witness type with one constructor | whoever returns bool | ran |
| `parse-wide-then-range-check` | property | every i64 out of range gives OutOfRange(n); clippy cast_possible_truncation, cast_sign_loss (pedantic) | a parser without the property | ran |
| `private-fields-only` | lint | clippy::partial_pub_fields and exhaustive_structs (restriction) together | a non_exhaustive struct with pub fields; &mut handed out | ran |
| `verify-the-abstraction-compiled-away` | compiler | const assert on size_of, for size only | instructions: rustc --emit asm, read by a person | ran |
| `xplat-fixtures` | prose | a CI matrix with every OS; no lint | all until it runs there | read |
| `an-unsigned-subtraction-checks-first` | type | type without Sub (E0369); overflow-checks = true in release; clippy arithmetic_side_effects (restriction), unchecked_time_subtraction (pedantic) | a saturating_sub that hides a wrong count | ran |
| `a-closed-pipe-is-a-normal-end` | lint | clippy::print_stdout (restriction); a test that closes the pipe | writeln! errors treated as failures | ran |
| `a-macro-names-its-paths-in-full` | test | trybuild pass case in a hostile file; clippy::crate_in_macro_def (suspicious, on) | names the hostile file does not shadow | ran |
| `a-refcell-borrow-ends-before-other-code-runs` | type | Cell, or a wrapper that returns values; clippy::await_holding_refcell_ref (suspicious, on) | the match form: significant_drop_in_scrutinee is silent for a RefCell | ran |
| `a-hash-map-has-no-order` | type | BTreeMap in signatures; clippy::iter_over_hash_type (restriction) | Go has no linter: go test -count=20 | ran |
| `nested-input-has-a-depth-limit` | test | input of 100,000 levels on a small stack returns an error | a walker without the test | ran |

### eBPF, kernel modules, unsafe Rust and low latency

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-bpf-program-lives-as-long-as-its-last-reference` | test | stop the service, then compare bpftool prog/link show with the expected list | a pin that is left on purpose and forgotten | ran |
| `a-bpf-record-is-defined-once` | compiler | _Static_assert(sizeof/offsetof) in the shared header; zerocopy::IntoBytes or bytemuck::Pod on the Rust type (refuses padding); map_value_after_delete.cocci | padding on kernels 6.6+ in C; a value read after delete through a copied pointer | ran |
| `a-dropped-event-is-counted` | lint | Coccinelle map_update_unchecked.cocci for bpf_ringbuf_output and bpf_perf_event_output; the verifier refuses a reserve without a null check | whether the null branch counts, and whether anyone reads the count | ran |
| `a-full-map-refuses-the-update` | lint | Coccinelle map_update_unchecked.cocci | whether the error is counted or only tested; the size of the map | ran |
| `a-kernel-field-is-read-through-core` | test | the load matrix: libbpf fails on an unresolved CO-RE relocation | a raw offset or a kernel header include, which load and read wrong bytes | ran |
| `a-kfunc-is-probed-on-the-running-kernel` | compiler | bpf_ksym_exists on a non-weak symbol is a compile error; the load matrix finds a strong kfunc | a strong kfunc that is never tested with the macro, unless the matrix has a kernel without it | ran |
| `a-kprobe-names-a-symbol-the-compiler-chose` | test | at start, look the target up in available_filter_functions; bpf_program__attach returns -ENOENT | a function inlined into some callers | ran |
| `a-probe-runs-on-the-core-it-traces` | test | count irq_work interrupts on the isolated CPU before and after | the cost of the program body | ran |
| `a-shared-bpf-counter-is-per-cpu-or-atomic` | lint | Coccinelle map_value_plain_add.cocci | it cannot see the map type, so a correct per-CPU map is reported as well | ran |
| `a-skeleton-is-configured-before-load` | test | a late write to rodata is a SIGSEGV, so any run of the loader finds it | a late write to a map or .bss, which is silent | ran |
| `a-per-cpu-buffer-has-one-user-at-a-time` | test | two programs, threads pinned to one CPU, preempt=full, owner stamp | only the hook types and kernels run | ran |
| `a-gpl-only-symbol-needs-a-gpl-module` | compiler | modpost: GPL-incompatible module uses GPL-only symbol (build error) | a false licence string | read |
| `a-message-on-a-hot-path-is-rate-limited` | detector | grep for pr_* / dev_* without _ratelimited in named hot files | which path is hot | read |
| `a-spinlock-disables-every-context-that-takes-it` | test | lockdep (CONFIG_PROVE_LOCKING); in addition clang 22 -Wthread-safety with __guarded_by for a missing lock | a context that no test enters | ran |
| `a-struct-for-user-space-is-zeroed-first` | lint | smatch -p=kernel: "check that r doesn't leak information (struct has a hole after ...)"; static_assert(sizeof == sum of the fields) | a buffer copied beyond the bytes written; a struct built in another file | ran |
| `a-user-pointer-is-copied-once-and-checked` | lint | sparse: "dereference of noderef expression"; smatch: "maybe return -EFAULT instead of the bytes remaining?" | a cast from unsigned long (not reported); the second read of one length (not reported) | ran |
| `an-error-pointer-is-tested-with-is-err` | lint | Coccinelle err_ptr_null_test.cocci (NULL test on ERR_PTR); scripts/coccinelle/null/eno.cocci (IS_ERR on kmalloc) | functions that are not in the list | ran |
| `exit-waits-for-everything-init-started` | lint | Coccinelle timer_freed_unsynced.cocci; KASAN with an unload loop | a missing rcu_barrier (KASAN and the oops find it only if a callback is late) | ran |
| `init-unwinds-in-reverse-what-it-did` | test | fail each step in turn, insmod twice | steps whose leak is silent (kmemleak finds memory only) | ran |
| `nothing-sleeps-in-atomic-context` | test | CONFIG_DEBUG_ATOMIC_SLEEP; in addition smatch "sleeping in atomic context" and locks/call_kern.cocci | a call that no test reaches and that is behind a function pointer | ran |
| `a-c-string-outlives-its-pointer` | lint | rustc dangling_pointers_from_temporaries (deny) | an owner in a variable that ends too early; a missing NUL | ran |
| `a-foreign-type-states-its-layout` | compiler | const _: () = assert!(size_of/offset_of); improper_ctypes, improper_ctypes_definitions = deny; E0793 for packed fields | a bool or an enum received from C is not reported | ran |
| `a-last-error-is-read-at-once` | type | one wrapper per call that returns io::Result | the order of lines inside the wrapper | ran |
| `a-panic-stops-at-a-foreign-caller` | compiler | Rust 1.81+ aborts at extern "C"; clippy::unwrap_used and panic in the callback module | it stops the damage and not the panic; no lint reports a missing catch_unwind | ran |
| `a-reference-promises-more-than-a-pointer` | test | Miri; trybuild compile_fail for an invented lifetime (E0597); rustc invalid_reference_casting, static_mut_refs; clippy::ref_as_ptr | what no test runs | ran |
| `a-returned-length-is-checked-against-the-buffer` | type | the wrapper takes &mut [u8] and returns &[u8] by buf.get(..n) | the unit and the NUL, function by function | read |
| `an-unsafe-block-states-its-proof` | lint | clippy::undocumented_unsafe_blocks, multiple_unsafe_ops_per_block, missing_safety_doc, not_unsafe_ptr_arg_deref = deny; unsafe_op_in_unsafe_fn = deny | whether the proof is true | ran |
| `memory-is-written-before-it-is-read` | test | Miri; clippy::uninit_vec; rustc invalid_value | what no test runs | ran |
| `send-and-sync-are-claims` | lint | clippy::non_send_fields_in_send_ty = deny (nursery); static_assertions::assert_not_impl_any! | the lint is silent on a struct that holds only a raw pointer | ran |
| `unsafe-stays-behind-a-safe-type` | lint | unsafe_code = "forbid" in every crate but one; clippy::partial_pub_fields | a safe method that breaks the invariant | ran |
| `a-callers-code-can-panic-half-way` | test | Miri with a Clone that panics on the n-th call | calls that no test makes panic | ran |
| `a-queue-without-a-bound-has-no-overload-behaviour` | lint | clippy::disallowed_methods with std::sync::mpsc::channel (add tokio unbounded_channel, crossbeam unbounded) | a VecDeque used as a queue; what the full queue does | ran |
| `no-coordinated-omission` | prose | a load generator with a fixed schedule | which generator was used | read |
| `no-false-sharing-on-a-hot-line` | compiler | const _: () = assert!(align_of::&lt;Hot>() == 128 && size_of::&lt;Hot>() == 128) | which fields are hot; perf c2c finds those | ran |
| `no-retry-loop-on-a-contended-path` | detector | grep compare_exchange inside loop in named hot files | which file is hot | read |
| `no-syscall-on-a-bounded-path` | test | seccomp in strict mode on the hot thread in a test, or strace -c; clocksource must be tsc | a branch that the test does not take | read |
| `transient-state-is-not-a-terminal-state` | type | enum Pop { Item, Empty, Retry } matched without a wildcard | what the caller does with Retry | ran |

### Java and the JVM side of low latency

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-speculated-path-deoptimises-when-the-input-changes` | test | warm-up test: RecordingStream on jdk.Deoptimization, assert none for the path when the unusual inputs run | inputs nobody thought of; timing differs per machine | ran |
| `a-view-is-not-a-copy` | lint | Error Prone ModifyCollectionInEnhancedForLoop:ERROR; type: take and store com.google ImmutableList or call List.copyOf in the constructor | Arrays.asList(..).add and List.of(..).add compile and no check tried reported them; a subList kept in a field | ran |
| `a-wrapper-type-is-not-free-here` | test | ThreadMXBean.getCurrentThreadAllocatedBytes() before and after a warmed loop, assert 0 | only the paths measured, only this JVM | ran |
| `close-what-you-open` | lint | Error Prone MustBeClosed + StreamResourceLeak at ERROR; SpotBugs OS_OPEN_STREAM, OS_OPEN_STREAM_EXCEPTION_PATH, OBL_UNSATISFIED_OBLIGATION | an ExecutorService never closed; close in finally that loses the first exception; a constructor of others not marked @MustBeClosed | ran |
| `design-for-inheritance-or-forbid-it` | compiler | javac -Xlint:this-escape -Werror for the constructor half; final or sealed classes for the rest (ArchUnit or Error Prone can demand it, not tried) | self-use between methods; package-private classes; javac shows it only after earlier -Werror findings are gone | ran |
| `equality-is-one-contract` | type | record with immutable components; javac -Xlint:overrides -Werror; Error Prone EqualsHashCode, ArrayRecordComponent, BigDecimalEquals at ERROR; jqwik interface EqualityLaws for compareTo | a class with a setter used as a key; a mutable list inside a record | ran |
| `exceptions-name-what-failed` | lint | Error Prone EmptyCatch, UnusedException, Finally, InterruptedExceptionSwallowed at ERROR; house check InterruptForgotten; javac -Xlint:finally | catch (Exception e) with a wrap is reported by nothing tried; log and carry on | ran |
| `identity-is-not-equality-for-boxes` | lint | Error Prone BoxedPrimitiveEquality, ReferenceEquality (also strings and records), EqualsIncompatibleType at ERROR | unboxing null in x == 1 or a ternary: NullAway at ERROR covers it where packages are @NullMarked | ran |
| `no-reference-to-internals-escapes` | lint | SpotBugs EI_EXPOSE_REP, EI_EXPOSE_REP2, MS_EXPOSE_REP (List.copyOf and clone() are accepted as clean); Error Prone MutablePublicArray | list elements that are mutable themselves; this given away in a constructor (-Xlint:this-escape, SpotBugs SC_START_IN_CTOR) | ran |
| `null-is-not-a-value` | lint | NullAway:ERROR with @NullMarked packages (JSpecify), -XepOpt:NullAway:OnlyNullMarked=true; ReturnsNullCollection | all of the null half incl. Optional returning null and Map.get; says nothing on Optional as a field or parameter; libraries without annotations | ran |
| `publish-safely-or-not-at-all` | property | jcstress with FORBIDDEN outcomes; Error Prone DoubleCheckedLocking, GuardedBy, Immutable, NonAtomicVolatileUpdate at ERROR; SpotBugs IS2_INCONSISTENT_SYNC | a field nobody annotated; x86 hid the half-built object in 89 million runs although the test for it is right | ran |
| `serializable-is-a-second-constructor` | type | record (its canonical constructor runs); existing detector no-serializable-domain-type; Error Prone BanSerializableRead at ERROR; -Djdk.serialFilter at run time | layout as an API; Serializable inherited from a supertype such as Exception | ran |
| `an-interrupt-is-passed-on` | lint | house check InterruptForgotten:ERROR (narrow catch, no stock Error Prone check sees it) + InterruptedExceptionSwallowed:ERROR (wide catch) | loop that spins with the flag set; cleanup under a set flag; late permit; code that hands the exception to a callback on purpose (RxJava, 23 reports) | ran |
| `a-repeating-task-catches-its-own-errors` | lint | Error Prone FutureReturnValueIgnored:ERROR makes the dropped ScheduledFuture visible; better a wrapper Repeating.every(..) that catches Throwable, with ArchUnit or a detector banning scheduleAt* outside it | a future kept in a field and never read; wrapper and ban not built | ran |
| `a-map-function-leaves-the-map-alone` | lint | house check MapFunctionTouchesMap:ERROR | recursion through another method line 5 is missed); two threads crosswise; slow loads | ran |
| `elapsed-time-is-a-nanotime-difference` | detector | regex: currentTimeMillis\(\) *- \| - *System\.currentTimeMillis \| nanoTime\(\) *[&lt;>] ; stronger: forbidden-apis ban on currentTimeMillis outside one Clock class | value stored in a variable first. Noisy: 88 lines in redisson, some compare stored timestamps rightly. Offer as a warning only | ran |
| `no-allocation-on-the-hot-path` | test | getCurrentThreadAllocatedBytes() delta asserted 0 (JVM half) | slow paths not run in the test | ran |
| `no-coordinated-omission` | test | harness records from the due time; HdrHistogram recordValueWithExpectedInterval where the loop is closed | nothing tells a reader which kind of loop made a number | ran |
| `no-false-sharing-on-a-hot-line` | test | JOL ClassLayout: assert field offsets at least 64 (128 with @Contended) apart, run with the production flags | arrays and separately allocated objects; which fields are hot | ran |
| `verify-ordering-on-the-weakest-target` | property | jcstress (JVM), in CI on an aarch64 runner | no aarch64 machine here, so only the x86 half was run | ran |

### Python and PyO3

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-type-hint-is-checked-or-it-is-a-comment` | lint | mypy --strict (or pyright strict) as a failing gate step | that the step exists and blocks; cast() and type: ignore with a reason | ran |
| `a-match-ends-in-assert-never` | type | Enum/Literal/union + assert_never; mypy enable_error_code=exhaustive-match or pyright reportMatchNotExhaustive catches the forgotten case _ too | if/elif chains over plain strings and bools, which have no closed type; with match over a closed type the cover is whole | ran |
| `an-iterator-is-consumed-once` | type | parameter typed Sequence[T]/Collection[T]; mypy arg-type refuses a generator; ruff B031 for groupby | a body that iterates an Iterable[T] twice; local generators read twice | ran |
| `a-copy-is-one-level-deep` | type | parameters typed Sequence/Mapping: mypy attr-defined, index | [[0]*n]*m, shallow copies of nested data, attributes of objects | ran |
| `a-value-type-is-frozen-and-validated` | type | @dataclass(frozen=True, slots=True): mypy misc/attr-defined; ruff S101, PLW1641 | that a class is frozen at all, dicts used as records, mutable field types | ran |
| `a-coroutine-never-blocks-the-loop` | lint | mypy unused-coroutine (default on), pyright reportUnusedCoroutine; ruff ASYNC2xx | unawaited half WHOLE; blocking half misses helpers, sync drivers, CPU loops (loop debug mode logs those over 100 ms) | ran |
| `every-task-has-an-owner` | lint | ruff RUF006 + mypy unused-awaitable | threads, executor futures, tasks stored and never awaited | ran |
| `a-datetime-carries-its-zone` | lint | ruff DTZ + a test run with TZ=America/New_York; pydantic AwareDatetime at the boundary (READ) | fromisoformat, combine, replace(tzinfo=None) | ran |
| `subprocess-run-checks-its-exit` | lint | ruff PLW1510 S602 S604 S605 | call(), Popen.wait(), timeout, "python" from PATH | ran |
| `a-with-block-owns-the-resource` | lint | ruff SIM115 + pytest filterwarnings=["error"] | locks, own classes with close(), generators | ran |
| `catch-only-what-you-can-handle` | lint | ruff E722 BLE001 S110 S112 B904 | a named exception caught around too much code; an exception that names nothing | ran |
| `the-gil-is-not-a-lock` | test | the threaded tests on 3.14t (plain counter loses about a million of 2.4 M; nothing on 3.14) | only races the test reaches; on a GIL build a pass proves nothing | ran |
| `truthiness-is-not-presence` | property | for every value of the type: f(x) uses x (hypothesis tries 0, "", [] at once); ruff F632 E711, mypy truthy-bool | each function needs its law; no linter flags x or default on int \| None | ran |
| `a-cancelled-await-leaves-shared-state-whole` | test | cancel_at_each_await(make, act, still_works): Task.cancel() at every suspension on a fresh object | one method per test; cancels between tasks; cancel before the first step | ran |
| `a-kept-exception-keeps-its-frames` | test | frames_left_in_cycles(act) with gc.DEBUG_SAVEALL | an exception kept in an attribute is no cycle, so it needs a weakref test | ran |
| `close-an-async-generator-with-aclosing` | detector | async_for_call.py: async for over a direct call; ruff ASYNC119 (preview) for yield in timeout/TaskGroup | a generator first bound to a name; fires on calls that return other iterables | ran |
| `a-cached-method-keeps-its-instance` | lint | ruff B019 | unbounded keys from outside; cached mutable results | ran |
| `a-forked-child-has-locks-and-no-threads` | test | audit hook on os.fork that raises when threading.active_count() > 1 (no_fork_with_threads.py) | sockets shared by a process without threads; threads started by C code; -W error::DeprecationWarning works on 3.15 only | ran |
| `a-string-is-a-list-of-letters` | type | parameter typed list[str] \| tuple[str, ...]: mypy and pyright refuse str | settings, URL parameters and class attributes that no checker sees | ran |
| `a-pyclass-borrow-is-checked-at-runtime` | type | #[pyclass(frozen)]: a &mut self method does not compile (E0271) | classes left mutable; no lint demands frozen | ran |
| `a-pyclass-holding-python-objects-traverses-them` | test | is_collected(make): weakref after gc.collect() | one test per class; a field added later | ran |
| `a-rust-error-maps-to-a-python-exception-type` | type | impl From&lt;MyError> for PyErr with a match that has no catch-all arm | an arm that maps to PyRuntimeError with a string | ran |
| `detach-from-the-interpreter-for-long-rust-work` | type | Python::detach requires Send: a Bound in the closure does not compile (E0277); clippy disallowed-types SendWrapper | that long work detaches at all: a test counts ticks of a second thread (1 attached, 194 detached) | ran |
| `never-block-on-a-rust-lock-while-attached` | lint | clippy disallowed-methods Mutex::lock, OnceLock::get_or_init, Once::call_once, JoinHandle::join; disallowed-types LazyLock | other lock crates and channels must be listed; also forbids a safe lock in detached code | ran |
| `parse-python-input-at-the-pyo3-boundary` | compiler | core crate without a pyo3 dependency; cargo tree -i pyo3 in it must exit 101 | sentinel defaults, checks inside the binding | ran |
| `ship-type-stubs-with-the-extension` | test | python -m mypy.stubtest &lt;mod> | types are not compared: a stub with wrong types exits 0 | ran |
| `test-the-extension-through-python` | test | pytest against the module maturin installed; wheel in a clean venv | that the gate runs it | ran |

### Shell, SQL and Rattle

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-command-in-a-loop-eats-its-input` | lint | ShellCheck SC2095 (default) | a function or script that calls ssh; any reader but the few it knows by name | ran |
| `a-destructive-path-is-proved-non-empty` | lint | ShellCheck SC2115 (default) | only "$d/"* and like forms; not "$d/build", not find "$d/" -delete, not other languages | ran |
| `a-failed-cd-stops-the-script` | lint | ShellCheck SC2164 (default) | switched off as soon as the file says set -e; CDPATH | ran |
| `a-filename-can-be-anything` | lint | ShellCheck SC2045, SC2035 | a missing -- before a variable; git output without -z | ran |
| `a-function-returns-its-last-commands-status` | test | (each named tool replaced by one that fails) | paths and tools the test does not name; no ShellCheck code reports it (fn, fn2) | ran |
| `a-loop-over-nothing-is-not-a-pass` | test | run the script in an empty folder and with a tool missing, expect non-zero; fails-with-its-tool.sh itself exits 2 when its tool was never called | needs one test per script | ran |
| `a-piped-loop-runs-in-a-subshell` | lint | ShellCheck SC2030 + SC2031 (default) | an exit or return inside the piped loop | ran |
| `a-pipeline-reports-its-last-command` | lint | ShellCheck SC2312 (optional) for the lost status; detector for \| grep -q and \| head | pipefail with an early reader is reported by nothing in ShellCheck (pfg) | ran |
| `a-redirect-empties-its-target-first` | lint | ShellCheck SC2094, SC2069 | grep x f \| tee f; a rewrite that is not atomic | ran |
| `a-test-operator-is-not-arithmetic` | lint | ShellCheck SC2071, SC2080 | ((n++)) under set -e; a zero-padded value in a variable | ran |
| `an-unmatched-glob-is-its-own-text` | test | run the script in an empty folder; shopt -s failglob in a check script turns it into a run-time error | no ShellCheck code (glob) | ran |
| `cleanup-lives-in-an-exit-trap` | lint | ShellCheck SC2064 for double quotes round the trap | no trap at all, two traps, dash and signals: nothing reports them | ran |
| `never-build-a-command-from-text` | lint | ShellCheck SC2156, SC2029, SC1090; zizmor template-injection for CI; detector for eval and sh -c "..$..." | eval and bash -c "$x" have no ShellCheck code; arithmetic on a value | ran |
| `shell-stays-small-and-checked` | lint | shellcheck with, in the gate | size, and whether logic belongs in a shell script | ran |
| `the-shebang-names-the-shell-it-needs` | lint | ShellCheck SC3010, SC3037, SC3040, SC3043, SC1017; shfmt -ln posix -d refuses bash syntax in sh | lost if .shellcheckrc says shell=bash; GNU against BSD tools; how callers start the script | ran |
| `a-constraint-admits-null` | test | finding "null passes the check or unique" (SQLite: "null passes the unique") | whole on PostgreSQL; in SQLite a nullable column under a CHECK is not found, only UNIQUE; on purpose nullable needs a list | ran |
| `a-join-multiplies-before-it-sums` | test | a fixture with two rows on every side and unequal amounts | each query needs its own | ran |
| `a-migration-is-tested-on-old-data` | test | migrate a kept database of the version before; compare its schema dump with a new one | rows nobody put into the kept database; squawk adding-required-field sees one form | ran |
| `a-migration-runs-whole-or-not-at-all` | test | run each migration with a fault after every statement and start again; detector for CONCURRENTLY IF NOT EXISTS | squawk prefer-robust-stmts ASKS FOR the harmful IF NOT EXISTS: exclude it for that statement | ran |
| `a-read-then-write-is-one-transaction` | property | for any order of N threads, what was taken + what is left = the start concurrent_withdrawals_add_up; a CHECK or EXCLUDE constraint where one fits | each decision needs its own property | ran |
| `a-schema-change-takes-a-lock` | lint | squawk 2.76: require-lock-timeout, require-concurrent-index-creation, constraint-missing-not-valid, changing-column-type, adding-field-with-default, adding-foreign-key-constraint, adding-not-nullable-field | lock_timeout before CONCURRENTLY is asked for and does harm (0 is not accepted either); lock and backfill in one transaction; other databases | ran |
| `a-write-transaction-says-so-at-the-start` | type | Write has write(), Read has not; begin_write() is TransactionBehavior::Immediate | the retry, and slow work inside the transaction | ran |
| `an-aggregate-over-nothing-is-null` | compiler | sqlx::query! gives sum() as Option&lt;T>, checked against the database | other drivers; what the null means | read |
| `an-index-is-used-only-if-the-plan-says-so` | test | finding "foreign key with no index on the child"; a test that EXPLAIN QUERY PLAN of a named query has no SCAN | plans change with the data | ran |
| `an-outer-join-is-undone-by-where` | test | a fixture with one left row that has no match | each query needs its own; sqlfluff 4.6.1 reports nothing | ran |
| `not-in-with-a-null-matches-nothing` | detector | NOT IN ( SELECT | &lt;> and NOT over a null; sqlfluff only has CV05 for = NULL | ran |
| `rows-have-no-order-unless-asked` | lint | sqlfluff AM09 (LIMIT without ORDER BY) | an ORDER BY that is not unique; code that takes the first row | ran |
| `a-clause-is-antt-not-rust` | compiler | the Rattle verifier: x &lt; 100 on i32, ^ as xor, a bool as a claim and a call in a clause are type errors | a - b and a / 0 check and say something else | ran |
| `a-foreign-contract-is-an-axiom` | test | diff NAME.verdict.axioms against a committed list in CI; an axiom not in BUILD.bazel is refused | whether the axiom is true | ran |
| `a-name-in-a-clause-pattern-binds` | test | the wrong body must be refused | misspelled names in later cases pass | ran |
| `a-proof-never-weakens-the-claim` | detector | proved = False \| unproved \| axioms \| #[partial] \| #[unconfined] added in a diff | an ensures made weaker | read |
| `a-rattle-name-is-copied-not-guessed` | compiler | the Rattle verifier: a name that does not exist is refused | time lost, not a wrong verdict | ran |
| `a-rattle-panic-runs-no-destructor` | compiler | #![never_panics] in the crate root | crates that may panic; what the last run left on disk | ran |
| `a-verdict-bounds-no-stack-or-time` | test | run the proved program on the largest input | larger inputs | ran |
| `an-operator-is-an-obligation-not-a-check` | compiler | the Rattle verifier: an open goal for each + [i] as | an unproved build has no check at all | ran |
| `break-the-body-to-test-the-contract` | test | mutate the body, expect a refusal | mutations nobody tried | ran |
| `only-a-program-build-gives-a-verdict` | detector | proved = False or unproved in BUILD.bazel | which command was reported as done | ran |
| `proved-safe-is-not-proved-correct` | compiler | #![total] or #![never_panics] as the crate default | what the ensures leaves out | ran |
| `the-rust-dialect-is-not-rust` | test | the same inputs through rustc and Rattle, compared | inputs nobody ran; union, static mut and Command are refused by the compiler | ran |
| `a-sourced-file-runs-in-the-callers-shell` | test | source the file under set -euf -o noclobber, IFS=: and an alias for grep; compare set -o, IFS and PWD before and after | options nobody listed | ran |
| `a-value-is-printed-with-printf` | lint | ShellCheck SC2059 for the format, SC3037 for echo -n under #!/bin/sh | echo "$x" is not reported (echo2) | ran |
| `a-value-in-a-pattern-is-a-pattern` | property | for any value v, set(k, v) then get(k) gives v back | ShellCheck SC2295 sees only ${x#$y}; sed and grep not at all (pat) | ran |
| `a-tools-output-depends-on-the-locale` | test | the suite once more under LC_ALL=de_DE.UTF-8 | ShellCheck SC2018 and SC2019 are for tr only | ran |
| `a-temporary-path-is-private` | detector | /tmp/name.$$ | a fixed name with no $$; folders another user owns | ran |
| `curl-calls-an-error-page-a-success` | detector | curl ... \| sh | curl -s with no -f elsewhere | ran |
| `rows-are-locked-in-one-order` | test | two sessions with the ids reversed | pairs of statements nobody paired | ran |

### HTTP, IAM, HTML, JavaScript and TypeScript

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-callback-receives-more-than-you-named` | lint | unicorn/no-array-callback-reference | callbacks that are not array methods; the named-options part (max-params 3 is a rough stand-in) | ran |
| `a-callback-you-were-given-can-throw` | test | a test that passes a callback which throws, at each place that calls one | nothing finds the place that calls the callback | read |
| `a-caught-value-is-unknown` | compiler | tsc strict (useUnknownInCatchVariables) + @typescript-eslint/only-throw-error, use-unknown-in-catch-callback-variable, no-explicit-any; eslint preserve-caught-error | catching only what you can handle; naming the failure | ran |
| `a-date-string-says-its-zone` | lint | local/date-literal-zone (literals); no-restricted-syntax NewExpression[callee.name='Date'][arguments.length=1] (all) | the zone of a value that arrives as data; a branded Instant type holds that inside the program | ran |
| `a-delay-is-a-minimum-and-has-a-ceiling` | lint | local/timer-ceiling + no-restricted-globals setInterval; in tests process.on('warning') that throws on TimeoutOverflowWarning | a delay computed from data, unless a test reaches it | ran |
| `a-dictionary-is-a-map` | lint | no-restricted-syntax on Record&lt;string, ...>; no-proto; no-prototype-builtins; node --disable-proto=throw | JSON.parse and Object.create results; --disable-proto=throw stops the write at run time, whoever makes it | ran |
| `a-global-regex-keeps-its-place` | lint | local/shared-stateful-regex | a pattern imported from another file or built with new RegExp; the $ in a replacement string | ran |
| `a-listener-is-removed-by-its-owner` | lint | unicorn/no-invalid-remove-event-listener | a listener that nobody tries to remove; a test that counts getEventListeners(signal) before and after | ran |
| `a-long-task-blocks-every-other` | lint | n/no-sync | a long loop; monitorEventLoopDelay in a load test | ran |
| `a-number-is-not-an-integer` | type | brand Int with one constructor int(text); eslint no-loss-of-precision, use-isnan, unicorn/prefer-number-properties | JSON.parse rounds before the brand is made: the schema must refuse unsafe integers | ran |
| `a-regex-can-take-exponential-time` | lint | redos/no-vulnerable; regexp/no-super-linear-backtracking report:potential; security/detect-non-literal-regexp | a pattern built from data (reported, not judged); RE2 removes the class | ran |
| `a-string-is-counted-in-code-units` | property | fast-check: truncate(s, n).isWellFormed() for fc.string({unit:'grapheme'}) | which unit the limit meant | read |
| `an-array-is-walked-with-for-of` | lint | no-restricted-syntax ForInStatement; no-sparse-arrays; @typescript-eslint/no-array-delete, no-for-in-array | splice inside a loop | ran |
| `an-error-event-needs-a-listener` | lint | no-restricted-syntax CallExpression[callee.property.name='pipe'][arguments.length>0] | an emitter with no error listener: nothing sees an absence | ran |
| `an-install-runs-other-peoples-code` | compiler | .npmrc ignore-scripts=true or strict-allow-scripts=true; min-release-age=7; npm ci | a hostile package that acts when imported; choosing the right name | ran |
| `every-promise-is-awaited-or-handled` | lint | @typescript-eslint/no-floating-promises, no-misused-promises | bounding concurrency, passing a signal; promises typed any | ran |
| `json-drops-what-it-cannot-say` | type | type Json as the parameter of the one send function | NaN and Infinity are numbers; an interface value needs a type alias; needs exactOptionalPropertyTypes for optional keys | ran |
| `readonly-is-a-compile-time-promise` | type | Deep&lt;T> read-only type; eslint no-param-reassign {props:true}; @typescript-eslint/prefer-readonly-parameter-types | an alias that is not read-only; the last lint is noisy on DOM and Promise parameters | ran |
| `sort-takes-a-comparator` | lint | @typescript-eslint/require-array-sort-compare {ignoreStringArrays:false}; unicorn/no-array-sort | a comparator that returns a boolean, unless its type is checked (tsc refuses boolean as number) | ran |
| `state-read-before-an-await-is-stale-after-it` | lint | require-atomic-updates | a decision made before the await, a stale screen, two processes; it also reports some correct code | ran |
| `text-never-becomes-html` | compiler | CSP require-trusted-types-for 'script' (browser) + no-unsanitized/property, method; no-script-url | javascript: addresses from data; templates made on the server; browsers without Trusted Types | ran |
| `a-discriminated-union-ends-in-never` | type | assertNever(x: never); @typescript-eslint/switch-exhaustiveness-check; no-restricted-syntax TSEnumDeclaration | branches written as if-chains; a bare boolean for a state | ran |
| `brand-a-domain-identifier` | type | Brand&lt;T, B> with one constructor | a primitive that nobody branded | ran |
| `test-the-javascript-you-ship` | test | npm pack, install in an empty project, import and run | which path the smoke test takes | ran |
| `a-control-is-a-native-element` | lint | html-validate prefer-native-element, no-implicit-button-type, element-permitted-content; axe button-name, aria-allowed-attr | a div with onclick and no role: neither tool reported it; links that swallow Ctrl+click | ran |
| `a-page-follows-the-readers-settings` | test | with reducedMotion:'reduce', document.getAnimations() has none running | dark mode, zoom, text size, forced colours | ran |
| `a-page-starts-with-five-lines` | lint | html-validate missing-doctype, element-required-attributes, element-required-content; axe html-has-lang, document-title, meta-viewport | a title that is present and says nothing; charset missing was not run | ran |
| `a-page-states-what-it-may-load` | compiler | the policy header itself; html-validate require-csp-nonce for inline scripts | a policy that allows too much; test that the header is there | ran |
| `an-image-says-what-it-is-for` | lint | html-validate wcag/h37; axe image-alt | whether the text says the finding | ran |
| `colour-is-never-the-only-signal` | lint | axe color-contrast | colour as the only signal; contrast over images | ran |
| `every-field-has-a-label` | lint | html-validate input-missing-label; axe label, label-title-only | the error text, name and autocomplete | ran |
| `focus-is-seen-and-comes-back` | test | press Tab through the page: each stop has an outline and is visible; axe tabindex | where focus goes when a dialog closes (native dialog does it) | ran |
| `headings-and-landmarks-are-the-outline` | lint | html-validate heading-level; axe heading-order, landmark-one-main, region | whether the headings tell the story | ran |
| `specificity-stays-flat-with-layers` | lint | stylelint declaration-no-important, selector-max-id 0, selector-max-specificity 0,3,0 | styles outside every layer (they win over all layers) | ran |
| `a-credential-stays-with-its-origin` | test | two local servers on two ports; print what the second received. In Rust, Policy::none() in the one client constructor | a second client made elsewhere | ran |
| `a-cross-origin-grant-names-its-origins` | type | an AllowedOrigin list parsed at start; a test that an unknown Origin gets no header | who is on the list | read |
| `a-forwarded-address-is-a-claim` | type | PeerAddr and ClientAddr, the second made only by the function that checked the peer | counting from the wrong end (one test) | read |
| `a-get-changes-nothing` | test | walk all GET routes with a read-only database user or PRAGMA query_only=1 | effects outside the database | read |
| `a-handler-stops-when-its-client-leaves` | test | drop the request future after 20 ms and count the finished work | only the handlers that have such a test | ran |
| `a-list-comes-in-pages` | type | a PageSize type that cannot exceed the maximum; Page&lt;T> as the only list answer | the query that reads everything first | read |
| `a-retried-request-acts-once` | test | send the same key twice at once and count the effects; UNIQUE (user_id, key) in the schema | routes that take no key | read |
| `a-server-finishes-what-it-accepted` | test | start a request that never ends, send the stop signal, expect the exit within the limit | readiness at the load balancer | ran |
| `a-shared-cache-keys-on-all-that-shaped-the-answer` | test | ask as two users and compare; every route behind a sign-in answers private or no-store (walk the route list) | an input that is in no test | ran |
| `a-status-says-who-must-act` | type | one enum ApiError, one match without _ (clippy::wildcard_enum_match_arm) | the choice of the number | ran |
| `an-answer-is-not-the-database-row` | type | no Serialize on the row type (E0277 when it is returned) | a field copied by hand into the view; a stored-JSON test shows that | read |
| `an-error-answer-hides-the-cause` | type | Internal(Reference) has no room for a message | the same answer for no such user and wrong password; errors that the framework writes by itself | ran |
| `every-request-has-a-limit` | test | send 3 MiB to every route, and call one that sleeps; expect 413 and 503 | cost inside the limit | ran |
| `a-credential-expires-and-has-an-owner` | lint | a query over the secret store: no expiry or no owner is an error | a rehearsed rotation; what else ends with the password (a test for each) | read |
| `a-federated-trust-pins-the-subject` | lint | a policy test (OPA or Cedar) on the trust document: sub condition present and no wildcard | trust made by hand in a console | read |
| `a-grant-ends-when-its-reason-ends` | lint | a grant row with NOT NULL expires_at; a scheduled comparison with the staff list | the reason itself | read |
| `a-grant-is-derived-from-use` | lint | a policy test that refuses * in Action and Resource; the provider's access analyser | whether a named right is needed | read |
| `a-passkey-is-two-factors-only-with-uv` | type | a TwoFactor value made only from an assertion with the UV flag | the library's setting | read |
| `a-principal-is-one-human-or-one-workload` | prose | enum Principal { Human, Workload } in the program | two people with one password | read |
| `a-token-is-verified-not-decoded` | type | RawToken has no claims; SignedIn only from Verifier::verify, which takes algorithm, issuer and audience | the header typ, key refresh; a second library imported beside it (ban it: clippy disallowed-methods, no-restricted-imports) | ran |
| `a-webauthn-ceremony-is-verified-server-side` | type | a challenge that verification consumes (webauthn-rs is built so) | the origin list and the UV setting | read |
| `a-workload-holds-no-stored-key` | detector | a scan of repositories, images and CI variables for key shapes | a key with no known shape | read |
| `an-iam-change-is-reviewed-as-code` | prose | branch protection, and a scheduled plan that must be empty | the reading by the reviewer | read |
| `an-oauth-client-uses-pkce-and-exact-redirects` | test | negative tests: no verifier, other redirect address, other state, each refused | clients of other people | read |
| `authorization-is-per-object-and-fails-closed` | type | OwnedOrder only from owned_by(&SignedIn, id); actions exist only on it; test as another user | the text of the query inside owned_by | ran |
| `phishing-resistant-means-origin-bound` | prose | the identity provider's policy, read back by a script | recovery paths | read |
| `standing-privilege-is-elevation-that-expires` | lint | a query: no administrator role without an end time | the emergency account | read |
| `a-key-press-may-belong-to-the-input-method` | lint | local/composition-key (new) | a comparison through a variable or a table of keys; a guard that reads isComposing but not 229 | ran |
| `a-path-has-one-form-before-it-is-judged` | test | walk the route list with the other spellings and expect the refusal | a proxy in front | ran |
| `a-server-checks-the-address-it-connects-to` | test | fetchOutside, the one client; property: an IPv4 address and its IPv6 form get one answer | another client in the program (no-restricted-globals fetch); ranges special to your network | ran |
| `an-email-address-is-not-an-identity` | type | find_user(&Issuer, &Subject), with no function that takes an Email; PRIMARY KEY (issuer, subject) | the linking flow | read |
| `a-secret-is-compared-in-constant-time` | type | Secret without PartialEq, one method matches (E0369 on ==); JS: security/detect-possible-timing-attacks | a missing account that skips the hash; a secret kept as a String; the lint goes by names | ran |
| `an-id-names-one-element-that-exists` | lint | html-validate no-dup-id, no-missing-references; axe aria-valid-attr-value on the rendered page | two components that only meet at run time, unless axe runs there | ran |

## Rules that stay text

### Global, shared state, agent tooling, disclosure and the project homes

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `attack-the-design-in-a-second-pass` | prose | none is realistic. A required "rejected alternative" section proves that text exists and not that anyone attacked anything | all of it | read |
| `check-the-claim-you-inherit` | prose | none for the act. A detector for "is absent / is disabled" in documents was measured: about 40 hits in local repositories, none useful; dropped | all of it; generated status files remove the need where they exist | ran |
| `a-condition-comes-before-its-instruction` | prose | none without judging a sentence | all | read |
| `one-idea-per-sentence` | prose | a length limit is possible (Vale sentence length) and measures length only | the idea count | read |
| `say-what-to-do` | prose | none | all | read |
| `the-verb-names-the-action` | prose | none | all | read |
| `a-model-turn-is-for-judgment` | prose | none; the reverse can be asserted: a script starts no model (tests/solo_mode.rs) | the choice itself | read |
| `add-only-what-was-asked` | prose | none; a diff has no record of the request | all | read |
| `anchor-outside-the-checked-partys-reach` | prose | none in general; file permissions or a list outside the repository per case | all | read |
| `decisions-log-records-rejected-alternatives` | prose | the sections engine can demand the word "Rejected"; the word is not the reason | all | read |
| `diff-against-the-known-good-state` | prose | git bisect run automates it when a failing command exists | the decision to do it | read |
| `measure-cost-per-task` | prose | none; a tally script gives the number, nothing forces its use | all | read |
| `review-against-contract-not-plan` | prose | none | all | read |
| `search-before-you-build` | prose | none | all | read |

### Go, tokio and Rust

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-rust-file-holds-more-than-rust` | prose | none | all | read |
| `design-types-first` | prose | none: an order of work | all | read |

### eBPF, kernel modules, unsafe Rust and low latency

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-verifier-rejection-is-read-at-its-instruction` | prose | none | how a person reads a log | read |
| `a-measurement-matches-the-regime-it-reports` | prose | none | whether the regime is that of production | read |
| `answer-the-requirement-at-its-layer` | prose | none | all | read |
| `attack-the-design-in-a-second-pass` | prose | none | all | read |
| `no-stall-inside-a-publication-window` | prose | none | what the scheduler does | read |
| `profiler-samples-where-it-can-stop` | prose | none | the choice of tool | read |

### Java and the JVM side of low latency

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `no-retry-loop-on-a-contended-path` | prose | choice of structure; a test can print attempts per operation at the production thread count | all of it | ran |
| `profiler-samples-where-it-can-stop` | prose | print UseCountedLoopSafepoints beside the profile | all of it | ran |
| `a-measurement-matches-the-regime-it-reports` | prose | JMH states warm-up and mode; nothing checks that it matches production | all of it | read |

### Python and PyO3

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-boundary-crossing-is-not-free` | prose | a benchmark through Python (per element 13.9 ms, list 1.3 ms, NumPy view 0.08 ms for 100,000 floats) | where the loop belongs is a design choice | ran |

### Shell, SQL and Rattle

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-verdict-is-of-the-sources-it-read` | prose | CI from a clean checkout | who may write the cache | read |
| `rattle-is-a-research-preview` | prose | a decisions-log entry | all of it | read |
| `settle-the-design-before-proving` | prose | - | all of it | read |

### HTTP, IAM, HTML, JavaScript and TypeScript

| Rule | Kind | Control | Still open | Tried |
|---|---|---|---|---|
| `a-table-holds-data-and-names-its-headers` | prose | no rule of axe 4.14 or html-validate 11.30 reported a table with no th | all of it; a text detector for &lt;table without &lt;th is possible | ran |
| `recovery-is-the-weakest-authenticator` | prose | - | all of it | read |
