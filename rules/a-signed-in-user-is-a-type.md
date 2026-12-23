+++
tag = "R:a-signed-in-user-is-a-type"
title = "A handler that needs a user takes one as an argument, and the check cannot be left out"
error_class = "Protecting routes with a middleware that somebody has to remember, or with a check in the handler's body, so that a route added in the wrong place is public, and nothing reports it"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0451 + type:TS2673 + pack-test:blackbox:a-signed-in-user-is-a-type", uncovered = "a handler that asks for no user, on a route missing from the test's list", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. With axum 0.8.9, a route added after `.layer(auth)` answered 200 without credentials, where the one added before it answered 401."
+++

```rust
async fn cancel(
    user: SignedIn,
    Path(id): Path<OrderId>,
    State(app): State<App>,
) -> Result<StatusCode, ApiError> {
    let order = app.orders.owned_by(&user, id).await?;   // needs the user, finds only their order
    order.cancel().await?;
    Ok(StatusCode::NO_CONTENT)
}
```

`SignedIn` has a private field, and only its `FromRequestParts` can make one, from a verified session
or token (`[R:a-token-is-verified-not-decoded]`). A handler that leaves it out has nothing to pass to
`owned_by`, so it does not compile.

* **In axum, `.layer` covers only the routes already added.** Put public and protected routes in two
  routers, add the layer to the finished protected one, and merge. `route_layer` does the same, and
  leaves an unknown path a 404 and not a 401.
* **Use the middleware as well as the type.** The layer refuses early, and the type proves that it was
  there.
* **Make a role a type too**: `Admin` in the signature, made only from a `SignedIn` who is one.
* **Being signed in is not being allowed.** Load by owner, not by ID with a check afterwards
  (`[R:authorization-is-per-object-and-fails-closed]`).
* **Test every route without credentials**, from a list of the routes, and name the public ones. A new
  route then fails the test until somebody has decided.

Failure-mode check, for each route: **if I delete the authentication middleware, does this still
compile and answer?**
