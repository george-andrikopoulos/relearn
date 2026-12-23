---
name: domain-http-api
description: "Engineering discipline for working in http-api. Covers: a credential stays with its origin; a cross origin grant names its origins; a forwarded address is a claim; a get changes nothing; a handler stops when its client leaves; a list comes in pages; a request is parsed before the handler; a retried request acts once; a server finishes what it accepted; a shared cache keys on all that shaped the answer; a signed in user is a type; a status says who must act; an answer is not the database row; an error answer hides the cause; every request has a limit"
---

# domain: http-api rules

## When a redirect leaves the origin, leave the credentials behind [R:a-credential-stays-with-its-origin]

> Written down from Commits undici 874a2794, 56c83883; reqwest 03db63a; go 6783377295; aiohttp 8b10afd4, 420599a8; urllib3 adb358f, 01cd60b -- in JavaScript, Rust, Go and Python -- read 2026-12-23.

A client that follows redirects sends your headers to an address that a server chose. Good clients
remove the credentials they know. They do not know yours.

| Header, on a redirect to another origin | Node 24 `fetch` |
|---|---|
| `Authorization`, `Cookie` | removed |
| `X-Api-Key`, or any name of your own | **sent** |

* **Turn redirects off for calls that carry a secret.** An API seldom needs them: `redirect: 'manual'`,
  `CheckRedirect` with `http.ErrUseLastResponse`, `Policy::none()`, `allow_redirects=False`. Treat a
  3xx as an answer to look at.
* **If you must follow, compare the origin: scheme, host and port.** The same host on another port, or
  `http` after `https`, is another origin. aiohttp and reqwest had each missed one of them.
* **Once removed, keep it removed.** Go brought the header back at the second redirect in a chain.
* **Prefer `Authorization` to a header of your own**, since clients know to remove it.
* **Compare names without regard to case**, and in every form in which headers can be given.
* **Remember what is not a header**: a key in the URL, a client certificate, the proxy's password, the
  body of a 307 or 308.
* **Test with two local servers on two ports**, and print what the second one received.

Failure-mode check: **if this server answered with a redirect to a host of its choice, which secret
would arrive there?**

The proxy form of "who am I talking to" is `[R:a-forwarded-address-is-a-claim]`.

## Allow named origins to read your answers, and never mistake CORS for access control [R:a-cross-origin-grant-names-its-origins]

A browser already refuses to let one site read another's answers. CORS headers *remove* that
protection for the sites they name.

* **List the origins**, complete with scheme and port, in the configuration. Compare whole strings:
  `ends_with("example.com")` accepts `evilexample.com`.
* **Never echo the request's `Origin` with `Access-Control-Allow-Credentials: true`.** The standard
  forbids `*` there, and echoing is the same thing in disguise.
* **`*` is right for public data** read without cookies or tokens, and only there.
* **Send `Vary: Origin`** when the answer depends on it, or a cache gives one site's permission to
  another.
* **It stops reading and not sending.** A simple POST from another site still arrives and still acts.
  That needs the protection in `[R:a-get-changes-nothing]`.
* **It binds browsers only.** Any other program ignores it, so every request is still authenticated
  and authorised.
* **Do not allow `null`**, which sandboxed frames and local files send.
* **Serve the page and the API from one origin where possible.** Then none of this is needed.

Failure-mode check, for each allowed origin: **if that site were taken over tomorrow, what could it
read as my users?**

## Headers such as X-Forwarded-For are claims, believed only when your own proxy wrote them [R:a-forwarded-address-is-a-claim]

A header is text from whoever is at the other end. `X-Forwarded-For: 127.0.0.1` costs an attacker
nothing, and defeats an allowlist that believes it.

* **Trust it only if the connection itself comes from your proxy.** Compare the peer's address with a
  configured list, and ignore the header otherwise.
* **Count from the right.** Each proxy appends the address that it saw, so with one trusted proxy the
  last entry is true and everything before it is a claim. The first entry is the easiest to forge.
* **Have the proxy overwrite the header, not append**, where it is the only one, and make sure that
  the service cannot be reached around it.
* **Make the two different types**: `PeerAddr` from the socket, `ClientAddr` from a function that has
  checked the peer. Rate limits and logs take the second.
* **Build links from a configured address, never from `Host`.** A password-reset mail built from it
  sends the token to whoever wrote the header.
* **An address is not an identity.** Many users share one, and one user has many. It is good for
  limits, and not for access.
* **A header that carries a user name from an identity proxy** is the same claim with more at stake.
  Verify the signed form that the proxy offers.

Failure-mode check, for each header read: **what happens if I send it myself with curl?**

## GET and HEAD change nothing, because browsers, caches and crawlers send them unasked [R:a-get-changes-nothing]

A GET is a question. Mail scanners open the links in a message, chat programs fetch a preview, browsers
load what they expect to be clicked, and any page can put your address in an `<img>`. None of them
means to act.

* **Every change is a POST, PUT, PATCH or DELETE.** A link in a mail opens a page with a button, and
  the button sends the POST.
* **A cookie travels with another site's request**, unless it is `SameSite=Lax` or `Strict`. `Lax` still
  sends it with a GET that opens the page, so a GET that acts has no protection at all.
* **For cookie sessions, protect the other methods too**: `SameSite`, and a check of `Origin` or a
  token. A plain form cannot send a JSON content type, so checking that type also helps.
* **Keep secrets out of the address.** It is stored in history, logs and `Referer`. A one-time token
  in a link is used once, soon, and by a POST.
* **Counting and logging are fine.** The client did not ask for them and is not answerable for them.
* **State what may be cached.** An answer about one user carries `Cache-Control: private` or `no-store`.
* **A search too large for an address may be a POST**, documented as one that changes nothing.

Failure-mode check, for each GET route: **if a robot opens it a thousand times tonight, what is
different tomorrow?**

## A handler is dropped at its next await when the client disconnects, so a change that must finish runs in its own task [R:a-handler-stops-when-its-client-leaves]

```rust
async fn pay(State(app): State<App>, Json(order): Json<PayOrder>) -> Result<Json<Paid>, ApiError> {
    let paid = app.tasks.spawn(charge_and_record(app.orders, order)).await??;
    Ok(Json(paid))
}
```

A user who closes the tab, a phone that changes network and a proxy that gives up all do this. It
happens every day, and never in a test with a patient client.

* **Give what must finish its own task**, and let the handler wait for that. Dropping the handler then
  drops the wait and not the work. The task has an owner, here a `TaskTracker`, so that shutdown waits
  for it (`[R:a-spawned-task-has-an-owner]`).
* **One database transaction needs no task.** Dropped before its commit, it rolls back.
* **Two systems do.** Better still, record the intention first and let a worker carry it out, which
  survives a crash as well.
* **For a pure read, being dropped is a gain**: the work stops when nobody wants the answer.
* **A `TimeoutLayer` drops in the same way**, so a limit on requests makes this more frequent.
* **The client does not know what happened.** It will ask again (`[R:a-retried-request-acts-once]`).

It is the general rule `[R:a-dropped-future-stops-at-its-await]`, with a stranger holding the switch.

Failure-mode check, for each `.await` in a handler that changes something: **if the client leaves here,
who finishes?**

## Every list has a largest page from its first version, and continues from the last item seen [R:a-list-comes-in-pages]

```json
{ "items": [ ], "next": "b3JkZXJzOjE4MjM" }
```

A limit is easy to have from the beginning and hard to add. A client that has always received
everything takes the first page for everything, and reports nothing.

* **Set a default and a maximum**, and document what a larger request gets: the maximum or a 422. Parse
  it into a type that cannot hold more.
* **Continue from the last item**: `WHERE (created_at, id) < (?, ?) ORDER BY created_at DESC, id DESC`
  with a `LIMIT`. An offset counts rows again on each page, and shifts when one is added or removed.
* **Order by something unique**, with the ID last (`[R:rows-have-no-order-unless-asked]`).
* **Make the cursor opaque**, and check it like any other input. A client that builds its own has
  fixed your schema.
* **Return an object, never a bare array.** An array has no place for `next`.
* **End with an absent `next`**, not with a short page. A page can be short because rows were filtered
  out.
* **Leave out the total** unless someone needs it. Counting can cost more than the page.
* **Page inside the server too.** A handler that loads all rows and then cuts has saved only the
  network.

Failure-mode check, for each list: **with a million rows, what does this request read, and what does
it send?**

## A request becomes a domain type before the handler runs, and unknown fields are refused [R:a-request-is-parsed-before-the-handler]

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

## A request that changes something can be sent twice and still acts once [R:a-retried-request-acts-once]

A lost answer and a lost request look the same to the client. Whoever retries for safety then acts
twice, and whoever does not retry may not have acted at all. Only the server can settle it.

* **Let the client name the attempt**: an `Idempotency-Key` header, one random value per intention and
  the same on every retry. Require it for whatever costs money or leaves the system.
* **Store the key with the effect, in one transaction**, under a unique constraint. A key checked
  first and stored later lets two parallel retries through (`[R:a-read-then-write-is-one-transaction]`).
* **Answer the repeat with the first answer**, status included, and not with an error.
* **Same key, other body: refuse** with 422. It is a bug in the client. Keep a hash of the body to see
  it.
* **Scope the key to the user**, and state how long it is kept.
* **Prefer an operation that repeats naturally**: `PUT /orders/{id}` with an ID made by the client,
  "set to 5" and not "add 1". Then no key is needed.
* **Pass the key on.** If the handler calls a payment service, that call can be repeated too.
* **PUT and DELETE are promised to be idempotent**, and proxies and libraries may repeat them unasked.
  Deleting what is already gone is a success, or a 404 that changes nothing.

Failure-mode check, for each request that changes something: **the answer was lost and the client sent
it again: how many are there now?**

## A server that is told to stop stops accepting, finishes what it has, and gives up after a limit [R:a-server-finishes-what-it-accepted]

```rust
let serve = axum::serve(listener, app).with_graceful_shutdown(stop.child_token().cancelled_owned());
tokio::select! {
    ended = serve.into_future() => ended?,
    () = async { stop.cancelled().await; tokio::time::sleep(GRACE).await } => {
        tracing::error!("requests were still open at the limit");
    }
}
```

* **`with_graceful_shutdown` waits without a limit.** Event streams, WebSockets and long polls do not
  end on their own. Give them the same stop signal, and put a limit around the whole.
* **Be reported unready first.** A load balancer goes on sending for a few seconds after the stop
  signal, so fail the readiness check, wait for it to notice, and then stop accepting.
* **Keep live and ready apart.** *Live* fails only when a restart would help. *Ready* says that it can
  serve now. A liveness check that asks the database restarts every instance when the database is
  slow.
* **Then finish the background work** that the requests left behind
  (`[R:shutdown-waits-for-what-was-started]`), and close the database last.
* **Start in the opposite order**: configuration, database and migrations first, and the port last. An
  open port means ready to whoever looks.

Failure-mode check: **during a deployment under load, what does a request see that arrived one
millisecond before the signal?**

## A shared cache keys on everything that shaped the answer, and never stores one that is personal [R:a-shared-cache-keys-on-all-that-shaped-the-answer]

> Written down from Commits undici cb75bbb3, 26c42c25, 270a8639; django 6e365f8d01, c0b7e5e4e4; netty f4081c5e9; deno 74ddcdd4e -- two of them with CVE numbers -- read 2026-12-23.

A cache answers the question "is this the same request?" with a key. Whatever changed the answer and is
not in the key makes two different requests look the same.

```http
Cache-Control: private, no-store      personal: a page for one signed-in user
Vary: Origin, Accept-Encoding         shared: these headers changed the answer
```

* **Mark a personal answer `private` or `no-store`** at the place that knows who is signed in. Make it the
  default for every route behind a login.
* **Never store an answer that sets a cookie**, in a shared cache, whatever its other headers say.
* **Name in `Vary` each request header that you read** to build the answer: `Origin`, `Accept-Language`,
  `Accept-Encoding`. Do it on every branch. Netty had left it out on one of three.
* **In a cache of your own, list the inputs and put each in the key**: method, host, path, query, user or
  tenant, language, version. A missing header and an empty one are two values.
* **Join the parts so that they cannot run together.** `"a" + "bc"` and `"ab" + "c"` are one key. Use a
  tuple or a separator that cannot occur.
* **Do not cache a failure as if it were the answer.** An outage of a second then lasts as long as the
  entry.
* **Test with two users**: ask as the first, ask as the second, and compare.

Failure-mode check: **which input could I change that changes the answer and not the key?**

What a cross-origin grant must say is `[R:a-cross-origin-grant-names-its-origins]`.

## A handler that needs a user takes one as an argument, and the check cannot be left out [R:a-signed-in-user-is-a-type]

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

## The status code tells the client whether to fix the request, to try again, or to give up [R:a-status-says-who-must-act]

Software reads the number. A retry library repeats a 503 and not a 400, a cache may keep a 200, and an
alert counts the 500s. The text in the body reaches none of them.

| Status | It tells the client |
|---|---|
| 400, 422 | the request is wrong: change it, and do not repeat it |
| 401 / 403 | say who you are / you may not |
| 404 | not here, also for what this user may not know of |
| 409, 412 | it conflicts with the current state: read again, then decide |
| 429, 503 | not now: come back after `Retry-After` |
| 500 | our fault, and someone should look |
| 502, 504 | a service behind us failed, or did not answer in time |

* **Decide it in one place**: one error enum for the API, and one exhaustive `match` from its variants
  to a status, with no `_` arm. A new failure then cannot compile until someone has chosen.
* **Give each error a stable code** in the body, such as `"code": "out_of_stock"`, for the cases that
  share a status. Clients must not compare messages.
* **A 500 means a bug or an outage.** If a client can cause one with a bad request, it is a missing
  4xx, and it hides the real ones.
* **201 with `Location`** for something made, **202** for something only accepted, **204** for nothing
  to say.
* **Send `Retry-After` with 429 and 503**, or each client invents a delay.

Failure-mode check, for each error a handler can return: **reading only the number, would a client do
the right thing next?**

## What the API sends is a type of its own, and a published field never changes its meaning [R:an-answer-is-not-the-database-row]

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

## An error answer carries a code and a reference, and the cause goes to the log [R:an-error-answer-hides-the-cause]

```json
{ "type": "https://api.example.com/errors/out-of-stock", "title": "Out of stock",
  "status": 409, "code": "out_of_stock", "reference": "01JF8Q3W" }
```

* **Write the cause to the log and give the client the reference** that finds it. Support then asks for
  eight characters and not for a screenshot.
* **Use one format for every error**, the framework's own included. RFC 9457 defines a common one,
  `application/problem+json`.
* **Make the safe way the only way.** The error type that becomes a response has a variant such as
  `Internal { reference }` with no field for a message, so there is no place for a database error's
  text to go.
* **Tell the client everything about its own mistake**: which field, and what was expected. Hiding
  that protects nobody. All wrong fields at once are better than one at a time.
* **Answer the same for "no such user" and "wrong password"**, and in about the same time.
* **Catch a panic at the edge**, with `tower_http`'s `CatchPanicLayer`, so that the client gets a 500
  and not a closed connection. Then count it as a bug.

Failure-mode check, for each error response: **which words in it came from a library?**

## Every request is limited in size, time and number before any work is done for it [R:every-request-has-a-limit]

```rust
let app = routes
    .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
    .layer(TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, REQUEST_LIMIT));
```

* **Size.** Axum's 2 MiB default holds for extractors such as `Json` and `Bytes`. A handler that takes
  the raw `Request` or streams the body has none, and `tower_http`'s `RequestBodyLimitLayer` covers
  both. Set it near what the route needs.
* **Inner sizes as well.** A small body can ask for much: a list of 100,000 IDs, a page size of a
  million, a deeply nested or compressed document. Put the maximum in the type.
* **Time.** Axum sets none. A `TimeoutLayer` drops the handler, so read
  `[R:a-handler-stops-when-its-client-leaves]` first.
* **Number.** Limit requests in progress, and refuse beyond that with 503. A fast refusal keeps the
  service alive, and a growing queue does not.
* **Per client.** Limit the expensive and the guessable -- login, search, export -- by account and by
  address, with 429 and `Retry-After`.
* **Header and idle time** are the reverse proxy's part, if there is one. Know whether it sets them.

Failure-mode check, for each route: **what is the most that one request may cost, and which line says
so?**

<!-- relearn:generated v0.1.0 sha256=b5feb46d1e4421bb590c5abad1bd76f91591818875b313d162c4f95329cd5366 rules=R:a-credential-stays-with-its-origin,R:a-cross-origin-grant-names-its-origins,R:a-forwarded-address-is-a-claim,R:a-get-changes-nothing,R:a-handler-stops-when-its-client-leaves,R:a-list-comes-in-pages,R:a-request-is-parsed-before-the-handler,R:a-retried-request-acts-once,R:a-server-finishes-what-it-accepted,R:a-shared-cache-keys-on-all-that-shaped-the-answer,R:a-signed-in-user-is-a-type,R:a-status-says-who-must-act,R:an-answer-is-not-the-database-row,R:an-error-answer-hides-the-cause,R:every-request-has-a-limit -- DO NOT EDIT; regenerate with `relearn build` -->
