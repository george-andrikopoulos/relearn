+++
tag = "R:shared-state-is-locked-or-owned"
title = "Data reached by two goroutines is owned by one, or guarded by a lock that is never copied"
error_class = "Reading and writing a map, slice, struct field or counter from more than one goroutine without synchronisation -- so concurrent map writes kill the process with a fatal error no recover can catch, other races produce torn or stale values, and a mutex copied with its struct by a value receiver or a range loop guards nothing"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
source = "Commits badger 0c13869; syncthing d324b2ac; pebble b47118f1 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:held.Guarded + lint:relearnvet/unlockpath + pack-test:heldtest.Hammer", uncovered = "state that is in no Guarded, and a race that no test executes", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Go's maps, slices and structs are not safe for concurrent use and its memory model gives a racy program no defined behaviour, yet the language makes sharing as easy as capturing a variable in a closure; the defect appears under load, intermittently, and only `-race` names it."
+++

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
