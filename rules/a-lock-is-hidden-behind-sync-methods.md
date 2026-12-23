+++
tag = "R:a-lock-is-hidden-behind-sync-methods"
title = "Put a lock inside a type whose methods are not async, so that no guard can cross an await"
error_class = "Passing an `Arc<Mutex<T>>` around and locking it wherever it is needed, so that sooner or later a guard is held across an `.await` -- which stops other tasks for as long as that wait takes, or for ever if the wait needs the same lock"
home = { kind = "domain", name = "tokio" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_types[R:a-lock-is-hidden-behind-sync-methods] + type:held::locked::Locked + lint:clippy::await_holding_lock", uncovered = "a call back into the same locked value from inside its own closure", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the tokio set. Codified from tokio's documentation of `tokio::sync::Mutex`, which recommends the standard mutex behind non-async methods for plain data."
+++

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
