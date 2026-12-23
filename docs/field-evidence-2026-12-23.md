# Rules checked against other people's bug fixes, 2026-12-23

A dated snapshot. The Go, tokio, Rust and unsafe-Rust rules were mostly written from documentation. This
is what happened when some of them were compared with bugs that real projects had to fix.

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

- After a rename, sync the directory as well (etcd cf31e1f60, 780ec6178).
- Remember an input as processed only after it loaded (grpc-go 4e49413d).
- Compare a file time with "different", not "newer" (vector 837a9dd98).
- Bring a URL path to one form before matching it (several caddy titles, diffs not read).

## Limits

- One reader chose what to read, and looked for these rules. That finds support more easily than doubt.
- All twelve are libraries or servers with careful maintainers. Application code may fail differently.
- A bug that was fixed shows that the mistake happens. It does not show that a rule prevents it.
- Examples were run on Go 1.27.5, Rust 1.96 nightly, tokio 1.55 and bytes 1.12.
