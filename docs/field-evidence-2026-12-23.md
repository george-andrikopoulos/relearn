# Rules checked against other people's bug fixes, 2026-12-23

A dated snapshot. Most rules here were written from documentation. This is what happened when they were
compared with bugs that real projects had to fix. The first pass covered Go, tokio, Rust and unsafe Rust. The
second, later the same day, covered the other languages and went back to Go and Rust with more projects. The
third ran the claims of the rules themselves, in every home. A review then opened the diffs behind the new rules.

# First pass

## What was read

Histories of twelve projects, as fetched on 2026-12-23. Rust: tokio, hyper, quinn, sqlx, vector, uv. Go:
etcd, prometheus, grpc-go, containerd, nats-server, caddy.

1. The titles of up to 45 recent bug-fix commits in each project, taken as they came, to find mistakes no
   rule covers.
2. A search of commit messages since 2021 for the mistake each rule names.
3. The message and the main part of the diff of about 100 commits. Only those count as evidence below.

## Corrections: rules whose advice was wrong or incomplete

| Rule | What was wrong | Evidence |
|---|---|---|
| `a-context-is-passed-and-honoured` | It gave `WithoutCancel` for work that must outlive a request, and did not say that this drops the deadline too | containerd a9d5caf7f (a lock held for 4.5 hours), ff39a9723 |
| `a-slice-shares-its-backing-array` | It gave `slices.Clone` and did not say that inner slices stay shared | containerd b73b82f2a, 70cfd7796, 46cdd0b48; nats-server 47c484f5, a83f2500, e4f2ce0f; caddy f89626aa |
| `a-dropped-future-stops-at-its-await` | "Database transactions roll back when dropped" was not true while `BEGIN` was waiting | sqlx f1e94ec3, after f93bbe87 had fixed it once; b3df1e5e |
| `defer-runs-when-the-function-returns` | "Release on the next line" has no answer when the function hands the thing on | the new rule below; nats-server 6172909b, 4d392c02 for locks |

## Additions to rules that were right

| Rule | Added | Evidence |
|---|---|---|
| `an-integer-conversion-wraps-silently` | Sum in a wider type; compare a length before adding to it | grpc-go 609c383f; nats-server f04c3b43, b893ddee; prometheus f2c3da8ba |
| `shared-state-is-locked-or-owned` | No callbacks under a lock; check again after unlocking | prometheus a11e73edd; caddy 99687582 |
| `only-the-sender-closes-a-channel` | If you cannot wait for every sender, never close | containerd 1dcd765fa; nats-server 698c76e9 |
| `every-goroutine-has-a-way-to-stop` | A goroutine never waits for itself; start it after the last step that can fail | nats-server 0ec3ef3a; containerd f012617ed |
| `a-lock-is-hidden-behind-sync-methods` | Wake and drop outside the lock; no `unwrap` of a lock in `Drop` | tokio 11d1ca09, 3536cd69, 55fbab70, 6303e188, babd90de; quinn 765abecf |
| `a-reference-promises-more-than-a-pointer` | A pointer made from a reference reaches only what the reference covers | quinn 9e1c1e57, b4653802, b83e917b; reproduced under Miri |

## New rules

| Rule | Home | Projects |
|---|---|---|
| `a-failed-step-releases-what-came-before` | go | caddy, containerd, etcd, nats-server, prometheus |
| `a-poll-keeps-the-latest-waker` | tokio | quinn, hyper, sqlx, tokio |
| `bytes-from-outside-never-reach-a-panic` | rust | sqlx, quinn, vector, uv |
| `a-state-is-recorded-before-it-is-announced` | global | sqlx, vector, grpc-go |

## Rules that a real bug confirmed as they stand

- **Go:** `an-http-call-has-a-timeout-and-closes-its-body` (etcd 1b01776cc, caddy 0bbda5c7),
  `every-error-is-checked-and-wrapped` (caddy f355b868), `a-zero-value-is-a-state` (prometheus 24884195d),
  `a-nil-pointer-in-an-interface-is-not-nil` (containerd 442969ef0),
  `the-go-directive-decides-loop-semantics` (containerd 485020ca8).
- **tokio:** `a-fan-out-has-a-limit` (vector 6ced6ca22), `a-lagging-receiver-is-not-a-closed-one` (vector
  42df33e0c), `a-spawned-task-loses-its-context` (vector 29b089daf, quinn 532ba7d8),
  `every-outside-wait-has-a-deadline` (uv bd8503a2c), `shutdown-waits-for-what-was-started` (vector
  9fc0f6048).
- **Rust:** `async-all-the-way` (uv d02f09503, sqlx 482c9427), `no-unwrap-in-production` (quinn 655a8ad0,
  sqlx f574e07d), `no-let-underscore-on-a-local` (vector 5befbcc52 turned on the matching lint).
- **unsafe Rust:** `a-last-error-is-read-at-once` (uv 17a86d83c), `memory-is-written-before-it-is-read`
  (quinn e87ba60f), `unsafe-stays-behind-a-safe-type` (uv 68a0928f1).

## Not confirmed, which is not the same as wrong

- **No case was read** for `a-panic-stays-inside-its-package`, `an-iota-constant-is-not-a-closed-set`,
  `decoded-json-is-not-validated`, `the-go-compiler-is-not-the-whole-checker`,
  `a-timer-in-a-select-loop-starts-again`, `an-interval-catches-up-in-a-burst`,
  `async-tests-run-on-paused-time`, `blocking-work-cannot-be-cancelled`, `a-spawned-task-has-an-owner`
  and eight of the unsafe-Rust rules.
- **The design rules cannot be judged this way**: types first, newtypes, typestate, visibility, borrowing
  in signatures and the like. A bug fix rarely says which design would have prevented it.
- **Practice differs on `unwrap`.** Outside tests, hyper has none and uses `expect` with a reason. tokio,
  quinn, sqlx and uv have between 144 and 315 matches each, by a rough text count.

## Seen, and not drafted, because one project is not a pattern

- After a rename, sync the directory as well (etcd cf31e1f60, 780ec6178). The second pass found it in five
  more projects, and it is now a rule.
- Remember an input as processed only after it loaded (grpc-go 4e49413d).
- Compare a file time with "different", not "newer" (vector 837a9dd98).
- Bring a URL path to one form before matching it (several caddy titles, diffs not read).

## Limits

- One reader chose what to read, and looked for these rules. That finds support more easily than doubt.
- All twelve are libraries or servers with careful maintainers. Application code may fail differently.
- A bug that was fixed shows that the mistake happens. It does not show that a rule prevents it.
- Examples were run on Go 1.27.5, Rust 1.96 nightly, tokio 1.55 and bytes 1.12.

# Second pass

## What was read

The histories of 128 more projects in twelve of the other homes and in Go and Rust again. The commit
messages were searched for the words a bug of each kind uses. For most hits only the title was read; for the
ones that looked like a rule, the message, and for some the diff. Nobody counted them. Only the commits named
in a rule's `source` count as evidence.

## New rules

| Rule | Home | Projects that had fixed it |
|---|---|---|
| `a-file-is-on-disk-before-its-name-points-to-it` | shared-state | etcd, pebble, prometheus, neon, tantivy, raft-engine |
| `a-worker-that-stops-tells-its-waiters` | shared-state | neon, consul, moby, h2, celery, netty, undici, trpc |
| `only-your-own-code-runs-under-a-lock` | shared-state | h2, celery, minio, consul, kafka, spring-framework |
| `a-check-before-the-lock-is-made-again-inside` | shared-state | nvm, zfs, h2, kafka, caddy, trpc |
| `an-argument-is-read-not-edited` | shared-state | moby, go, go-redis, quic-go, fastify, deno, vite, typeorm, socket.io, urllib3, polars, celery |
| `a-wait-is-capped-before-it-grows` | global | nomad, consul, grpc-go, prometheus, go-redis, tokio, reqwest, tonic, rust-libp2p, hickory-dns, hyper, tikv |
| `a-credential-stays-with-its-origin` | http-api | undici, reqwest, go, aiohttp, urllib3 |
| `a-shared-cache-keys-on-all-that-shaped-the-answer` | http-api | undici, django, netty, deno |
| `a-one-time-code-is-spent-in-one-step` | iam | keycloak, dex, gitea, authelia |
| `a-cancelled-await-leaves-shared-state-whole` | python | aiohttp, cpython, celery, redis-py |
| `a-callback-you-were-given-can-throw` | javascript | trpc, socket.io, undici, hono |
| `an-announced-length-is-a-claim` | go | go-redis, etcd, pebble, moby |
| `a-pooled-buffer-is-not-yours-after-put` | go | fasthttp, nats-server, pebble, tracee |
| `a-string-is-cut-at-a-char-boundary` | rust | nushell, influxdb, cargo, qdrant, vector, uv, polars |
| `a-comparator-is-a-total-order` | rust | hickory-dns, vector, nushell |
| `a-function-returns-its-last-commands-status` | shell | acme.sh, nvm, pi-hole, bats-core |

## Additions to rules that were right

Each addition names its commit in the rule: `cleanup-lives-in-an-exit-trap`,
`never-build-a-command-from-text`, `authorization-is-per-object-and-fails-closed`,
`a-token-is-verified-not-decoded`, `a-control-is-a-native-element`,
`a-write-transaction-says-so-at-the-start`, `a-struct-for-user-space-is-zeroed-first`,
`init-unwinds-in-reverse-what-it-did`, `a-bpf-record-is-defined-once`,
`verify-ordering-on-the-weakest-target`, `no-false-sharing-on-a-hot-line`,
`only-the-sender-closes-a-channel`, `shared-state-is-locked-or-owned`, `exceptions-name-what-failed`,
`close-what-you-open`, `detach-from-the-interpreter-for-long-rust-work`. An addition may rest on one project;
a new rule may not. `a-state-is-recorded-before-it-is-announced` gained celery, zfs and guava, no longer
says that it is for Rust and Go only, and moved from `global` to the new home `shared-state`.

## What was run, and what was not

| Claim | Result |
|---|---|
| `fetch` on a redirect to another port, Node 24.20 | `Authorization` and `Cookie` dropped, `X-Api-Key` sent |
| 100 ms doubled in Go 1.27 | negative at the 37th doubling, zero at the 64th; a negative timer fires at once |
| `Duration` and `Instant` sums past the top, Rust 1.96 | panic; the `checked_` and `saturating_` forms do not |
| 1000 lists with NaN, `partial_cmp` with a fallback | 148 panicked, 685 returned numbers out of order |
| Three requests that share one default array of one cookie, Node 24 | the array holds four cookies |
| `tls.Config.Clone()`, then an edit of `NextProtos`, Go 1.27 | the caller's slice changed |
| A second `RLock` while a writer waits, Go 1.27 | blocks |
| A slice kept after `Pool.Put` | later reads the next user's text |
| A two-byte body that announces 60 MB, Go 1.27 | `make` takes 60 MB, `io.CopyN` into a buffer under one |
| A handler that throws before the bookkeeping, Node 24 | the caller waits for ever |
| Status of a function that ends in `if`, `echo` or a false test, bash 5.2 | 0, 0, and 1 |

**Not run in this pass:** the Python rule, the power cut in the file rule, the login race, the
cache rule, and every addition to the eBPF, kernel-module, Java, pyo3 and IAM rules. Those rest on the commits.

## Rules that a real bug confirmed as they stand

- **Shell:** `a-redirect-empties-its-target-first` (acme.sh 6467ca97, pi-hole),
  `a-loop-over-nothing-is-not-a-pass` (bats-core fbd904b), `a-pipeline-reports-its-last-command` (pi-hole
  a6616ca6), `a-declaration-hides-its-commands-exit` (nvm 22714eb), `quote-every-expansion` (acme.sh 75c5686b).
- **JavaScript:** `a-dictionary-is-a-map` (undici ca5111ee, socket.io 830e3642),
  `an-error-event-needs-a-listener` (socket.io f8e87464), `nullish-is-not-falsy` (typeorm 413f0a68),
  `a-regex-can-take-exponential-time` (undici 830d41b4), `a-listener-is-removed-by-its-owner` (trpc 95f0b5c6),
  `state-read-before-an-await-is-stale-after-it` (trpc 65cfaadc).
- **Java:** `publish-safely-or-not-at-all` (caffeine 97ab0f11, kafka 34ea45cf6c), `equality-is-one-contract`
  (agrona b495956c).
- **Kernel and eBPF:** `exit-waits-for-everything-init-started` (zfs 41b1dc1b3),
  `a-bounds-check-is-on-the-register-it-guards` (tetragon fe06297f3).
- **Others:** `no-retry-loop-on-a-contended-path` (agrona 8161d4c2), `a-value-is-bound-never-spliced` (pi-hole
  63a1e2f3), `a-datetime-carries-its-zone` (gitea dbb18507c, the same mistake in Go),
  `never-block-on-a-rust-lock-while-attached` (pyo3 d120c2b7).

## Seen, and not drafted

- Holding a permit when the wait for it is interrupted (redisson c1b02f29e, 2644b2b57) or a predicate throws
  (resilience4j 2f3d998c). Two Java projects.
- NUL characters in JSON are refused by PostgreSQL (mattermost c47f72640).
- A lock held while a virtual thread is pinned (jackson-databind 48124cdba).

## Limits of this pass

- The search used words such as "deadlock" and "leak". A mistake that maintainers name otherwise was not found.
- Popular projects fix what their users report. Mistakes that nobody notices are missing here too.
- Whether any of these rules changes what a model writes has not been measured.

# Third pass

## What was done

Seven reviews, each with some of the homes, did three things: they **ran** the claims in the rules, read more
project histories, and looked for a stronger control for each rule. The compilers and servers that were missing were
installed: Python 3.9 to 3.15 with and without the GIL, JDK 25, PostgreSQL, MySQL, SQLite, nginx, several
shells, and virtual machines with kernels from 5.10 to 7.0. The controls are in
`docs/control-proposals-2026-12-23.md`.

## Corrections: claims that were wrong, out of date or incomplete

These were found by running the claim. Almost all of them had been written from documentation.

| Rule | It said | What happened |
|---|---|---|
| `a-bounds-check-is-on-the-register-it-guards` | put `barrier_var` after the check | six kernels refused the rule's own example when built for `-mcpu=v2`; with the barrier first, all accepted it |
| `a-shared-bpf-counter-is-per-cpu-or-atomic` | per-CPU means no lost update | two programs on one CPU lost updates |
| `a-user-pointer-is-copied-once-and-checked` | `make C=1` checks it | with a sparse that the tree rejects, the build checks nothing and exits 0 |
| `a-bpf-record-is-defined-once` | nothing about a hole in the record; the reviewer expected the verifier to refuse it | it does up to 6.1; on 7.0 kernel address bytes reached user space |
| `no-false-sharing-on-a-hot-line` | align to 64 bytes | 64 removes most of the cost on the machine tried; other libraries use 128, and so does the example now |
| `a-credential-stays-with-its-origin` | good clients drop the credentials they know | on another port of the same host, Go, node-fetch and urllib send both |
| `a-shared-cache-keys-on-all-that-shaped-the-answer` | nothing about `Cookie` | `max-age` alone gave one user's page to the next |
| `the-gil-is-not-a-lock` | `counter += 1` loses updates | not on 3.10 to 3.15 with the GIL; it does on 3.9, on free-threaded builds, and with a call in the middle |
| `a-coroutine-never-blocks-the-loop` | `-W error::RuntimeWarning` fails the test | it prints and exits 0 |
| `a-datetime-carries-its-zone` | ruff finds each naive datetime | not from `fromisoformat`, `combine` or `replace(tzinfo=None)` |
| `open-names-its-encoding` | ruff's PLW1514 finds it | only with `preview = true` |
| `async-all-the-way` | a nested `block_on` deadlocks, and nothing reports a guard held across an await | tokio's panics; clippy reports the guard by default |
| `an-http-call-has-a-timeout-and-closes-its-body` | read the body to the end to reuse the connection | on Go 1.27 `Close` reads up to 256 KB itself |
| `every-error-is-checked-and-wrapped` | errcheck reports `_ = f.Close()` | only with `check-blank: true` |
| `a-nil-pointer-in-an-interface-is-not-nil` | `nilness` is in go vet | it is not |
| `publish-safely-or-not-at-all` | a field set before the thread starts is not published | `start()` publishes it |
| `serializable-is-a-second-constructor` | no constructor runs | a record's does |
| `profiler-samples-where-it-can-stop` | a counted loop is missing from the profile | not under the default collector; under Parallel and Serial it is |
| `no-retry-loop-on-a-contended-path` | contention hardly moves the mean | at 16 threads the mean was 2396 ns against 319 |
| `seal-the-alternatives` | each incomplete switch fails to compile | an old switch statement over an enum compiles |
| `close-what-you-open` | an executor needs three calls to stop | it has had `close()` since JDK 19 |
| `a-view-is-not-a-copy` | changing a list while walking it throws | not when the last but one element goes |
| `errexit-is-off-inside-a-condition`, `a-piped-loop-runs-in-a-subshell` | one behaviour for all shells | dash and zsh differ |
| `a-foreign-key-is-checked-only-if-switched-on` | other databases always enforce them | MySQL and PostgreSQL can switch it off as well |
| `an-index-is-used-only-if-the-plan-says-so` | an index on (a, b) does not serve b alone | it can, when a has few values |

More than these were found. The smaller ones are in the history of the rules. **Two additions from the
second pass were wrong too**: the Go example in `a-wait-is-capped-before-it-grows` overflowed near the largest value, and
`signal-needs-a-consequence` made a false claim about a lint. Both were corrected before they were published.

## New rules

A rule needed the same mistake, fixed in at least three projects. The commits are in each rule's `source`.

- **ebpf** (1): `a-per-cpu-buffer-has-one-user-at-a-time`.
- **go** (4): `a-loop-that-ends-is-asked-why`, `a-second-try-needs-a-new-body`,
  `a-wrapped-writer-keeps-its-abilities`, `an-error-answer-ends-the-handler`.
- **html** (1): `an-id-names-one-element-that-exists`.
- **http-api** (4): `a-local-server-checks-host-and-origin`, `a-path-has-one-form-before-it-is-judged`,
  `a-return-address-is-parsed-before-it-is-followed`, `a-server-checks-the-address-it-connects-to`.
- **iam** (3): `a-secret-is-compared-in-constant-time`, `a-sign-in-starts-a-new-session`,
  `an-email-address-is-not-an-identity`.
- **input-output** (2): `a-hash-map-has-no-order`, `nested-input-has-a-depth-limit`.
- **java** (6): `a-case-change-names-its-locale`, `a-map-function-leaves-the-map-alone`,
  `a-permit-is-given-back-once-on-every-path`, `a-repeating-task-catches-its-own-errors`,
  `an-interrupt-is-passed-on`, `elapsed-time-is-a-nanotime-difference`.
- **javascript** (1): `a-key-press-may-belong-to-the-input-method`.
- **python** (6): `a-cached-method-keeps-its-instance`, `a-forked-child-has-locks-and-no-threads`,
  `a-kept-exception-keeps-its-frames`, `a-string-is-a-list-of-letters`, `an-exception-survives-pickling`,
  `close-an-async-generator-with-aclosing`.
- **rust** (7): `a-canonical-path-is-for-comparing`, `a-closed-pipe-is-a-normal-end`,
  `a-macro-names-its-paths-in-full`, `a-path-is-not-a-string`, `a-refcell-borrow-ends-before-other-code-runs`,
  `an-unsigned-subtraction-checks-first`, `each-feature-builds-alone`.
- **shell** (7): `a-lock-is-taken-in-one-step`, `a-sourced-file-runs-in-the-callers-shell`,
  `a-temporary-path-is-private`, `a-tools-output-depends-on-the-locale`, `a-value-in-a-pattern-is-a-pattern`,
  `a-value-is-printed-with-printf`, `curl-calls-an-error-page-a-success`.
- **sql** (3): `a-statement-has-a-limit-on-its-parameters`, `postgres-text-refuses-the-nul`,
  `rows-are-locked-in-one-order`.
- **unsafe-rust** (1): `a-callers-code-can-panic-half-way`.

`a-kept-exception-keeps-its-frames` was drafted in the second pass and waited for a Python to run on.

## Seen, and not drafted

- A key for shared work that leaves out one of the options (moby, traefik). Two projects.
- A returned borrow tied to the wrong owner (git2-rs, libbpf-rs, nix) became a bullet in
  `a-reference-promises-more-than-a-pointer`, because the rule was there.

## Limits of this pass

- **No aarch64 machine.** Loom and Miri show the ordering mistakes; real hardware was not tried. The false-sharing
  figures come from one AMD processor.
- **The Rust claims ran on Windows only**, except for the unsafe and kernel ones.
- **For most cited commits the title and the message were read, not the diff.** All but one of the hashes were
  looked up in clones; the other belongs to Rattle.
- **Not run:** a power cut, Celery's memory figure, a `cargo test` link failure on Linux, KUnit, seccomp for
  the no-syscall rule, tokio-console, and the examples of `verify-the-abstraction-compiled-away`,
  `errors-name-what-failed` and `module-visibility-is-deliberate`.
- Whether any of these rules changes what a model writes has still not been measured.

# Review of the new rules

Two reviewers who had not written the rules opened the diff of every commit cited by the 66 rules added that
day, and ran the examples. The rules had already been published, so what follows corrects published text.

| Verdict on a citation | Rows |
|---|---|
| supports the rule | 498 |
| weak: near the mistake, or behind one bullet only | 96 |
| does not show the mistake | 17 |

Citations that do not show the mistake were removed or replaced. **One rule had fewer than three projects**,
`an-announced-length-is-a-claim`; three more were found, and it now has five. Many `incident` texts gave a
project count that was too high, and those are corrected.

| Rule | What was wrong |
|---|---|
| `a-comparator-is-a-total-order` | the example sorted by `to_bits()`, which puts negative numbers last |
| `a-wait-is-capped-before-it-grows` | the Rust line stopped at 4.3 s for a base of 1 ns; the Go loop ran on with a base of zero |
| `a-loop-that-ends-is-asked-why` | after a broken read the loop does see something: the line that was cut off |
| `a-wrapped-writer-keeps-its-abilities` | `Unwrap` alone breaks `Flush` for a wrapper that buffers |
| `a-local-server-checks-host-and-origin` | the check let through a GET from another site, which carries no `Origin` |
| `a-return-address-is-parsed-before-it-is-followed` | a `blob:` address has your origin and was accepted |
| `a-tools-output-depends-on-the-locale` | `[[:lower:]]` as a guard accepts é and ß under UTF-8 |
| `a-lock-is-taken-in-one-step` | it did not say that deleting the file under `flock` lets a second run in |
| `a-hash-map-has-no-order` | nomad's semgrep rule forbids the clock, not walks over a map |

The lesson is about method. The third pass had read titles and messages for most commits, and 17 of 611
citations did not hold when the diff was opened.
