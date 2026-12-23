+++
tag = "R:an-answer-is-not-the-database-row"
title = "What the API sends is a type of its own, and a published field never changes its meaning"
error_class = "Serialising the database or domain type directly as the response, so that a new column is published by accident, and a rename inside breaks clients outside"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0277 + pack-test:blackbox:an-answer-is-not-the-database-row", uncovered = "a database type that somebody marks as fit to send", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. A row type that can be serialised publishes whatever is added to it."
+++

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
