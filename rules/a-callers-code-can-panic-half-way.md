+++
tag = "R:a-callers-code-can-panic-half-way"
title = "Leave a value valid before each call into code you did not write, because that code can panic"
error_class = "Calling a Clone, a Drop, a closure or an iterator from inside unsafe code while a length, a count or a slot is not yet true, so that a panic there runs the destructor on memory that holds no value, or frees it twice"
home = { kind = "domain", name = "unsafe-rust" }
created = "2026-12-23"
origin = "codified"
source = "Commits hashbrown 1fa1dcc; rust-smallvec 04093b5, 1f40252, 26b2490; tokio a82bdeeb, 82e70af0; rayon 9bb8a6d; imbl-sized-chunks c438e1d1 -- read 2026-12-23. The two functions below were run under Miri, nightly 1.103.0 of 2026-12-18"
status = { kind = "partial", by = "pack-test:held_ffi::testing::panic_everywhere", uncovered = "a panic in a caller's drop, eq, hash or closure, and any container that no such test covers", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Five of them had repaired state left half changed by a panic. hashbrown had a guard for this case, and it was wrong by one, so a panic in Clone dropped an element that had never been written."
+++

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
