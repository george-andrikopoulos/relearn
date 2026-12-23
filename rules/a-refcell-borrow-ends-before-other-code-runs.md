+++
tag = "R:a-refcell-borrow-ends-before-other-code-runs"
title = "End a RefCell borrow before you call anything that can come back"
error_class = "Holding a borrow of a RefCell across a callback, an event, a system call that delivers messages, or an await, so that the same thread asks for it again and the program panics with \"already borrowed\""
home = { kind = "domain", name = "rust-std" }
created = "2026-12-23"
origin = "codified"
source = "Commits zed 78f5d7446, a658e1d3b; bevy cc4398e17; deno 20a89d46c; actix-web f6ff056b; wezterm 900bab10; cargo 3f2ece7a9, 628ae1d7e; meilisearch 0a21d9bfb -- read 2026-12-23"
status = { kind = "partial", by = "lint:clippy::disallowed_types[std::cell::RefCell]", uncovered = "a `RefCell` that a dependency hands out", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had fixed it. In zed and wezterm a Windows call delivered a window message before it returned, and the handler wanted the same cell."
+++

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
