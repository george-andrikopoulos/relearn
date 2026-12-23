+++
tag = "R:a-request-is-parsed-before-the-handler"
title = "A request becomes a domain type before the handler runs, and unknown fields are refused"
error_class = "Taking a request body as raw JSON, or as a struct of strings and numbers that the handler then checks, so that one handler forgets a check, and a misspelled or forbidden field is ignored without a word"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:clippy::disallowed_types + lint:body-without-schema-js + pack-test:blackbox:a-request-is-parsed-before-the-handler", uncovered = "a request type of plain strings and numbers whose range the handler checks", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. With axum 0.8.9, a body holding the extra field `\"admin\": true` was answered with 200, and with 422 once the type said `deny_unknown_fields`."
+++

```rust
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceOrder { customer: CustomerId, lines: NonEmpty<OrderLine> }

async fn place_order(Json(order): Json<PlaceOrder>) -> Result<Json<Placed>, ApiError> {
    place(order).await
}
```

The handler's signature then states what it needs, and a request that does not fit never reaches it.
`CustomerId` checks itself while it is read (`#[serde(try_from = "String")]`), so there is no other way
to make one. This is `[R:parse-dont-validate]` at the edge of an HTTP service.

* **Refuse unknown fields in what you accept.** A client that sends `quantitiy` learns of it now.
  Ignore unknown fields in an answer that you receive, so that the other side can add some.
* **Parse the path, the query and the headers too**, into the same types: `Path<OrderId>`, not
  `Path<String>`.
* **Keep absent and null apart** where a partial update needs it: "not mentioned" leaves a value alone,
  and `null` clears it.
* **Turn the framework's refusals into your error format.** Axum answers 415, 400 or 422 with plain
  text of its own, unless the extractor is wrapped.
* **Never let a client's field reach a query as a column, a sort order or a file path.** Parse it into
  an enum of what is allowed.

Failure-mode check, for each handler: **which `if` in its body is about the shape of the request?**
