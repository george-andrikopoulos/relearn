+++
tag = "R:a-check-before-the-lock-is-made-again-inside"
title = "Repeat a check after you get the lock, and compare the thing itself, not only its name"
error_class = "Deciding before a lock or a wait, and acting after it on the old answer, so that finished work is done over, or the replacement is changed instead of the thing that was checked"
home = { kind = "domain", name = "shared-state" }
created = "2026-12-23"
origin = "codified"
source = "Commits nvm 739a1f2; zfs a2dee0d84; h2 be12983; kafka 23d53d245f; caddy 99687582; trpc 65cfaadc -- in shell, C, Rust, Java, Go and TypeScript -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::OnceMap + lint:clippy::disallowed_types[std::sync::Mutex]", uncovered = "whether a check in one lock call and the act in the next, or state outside the process, can race", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects in five languages had fixed it, and h2 a near relative with no lock in it. nvm replaced an installation that had finished while it waited, with the packages the user had put in it."
+++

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
