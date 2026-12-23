---
name: domain-http-api
description: "Engineering discipline for working in http-api. Covers: a credential stays with its origin; a cross origin grant names its origins; a forwarded address is a claim; a get changes nothing; a handler stops when its client leaves; a list comes in pages; a local server checks host and origin; a path has one form before it is judged; a proxy removes the headers it sets; a request is parsed before the handler; a retried request acts once; a return address is parsed before it is followed; a server checks the address it connects to; a server finishes what it accepted; a shared cache keys on all that shaped the answer; a signed in user is a type; a size limit counts the unpacked bytes; a status says who must act; an answer is not the database row; an error answer hides the cause; an uploaded file is not a page of yours; every request has a limit"
---

# domain: http-api rules

## When a redirect leaves the origin, leave the credentials behind [R:a-credential-stays-with-its-origin]

> Partly held by lint:clippy::disallowed_methods + type:TS2353 where the controls pack is installed; code that makes its own HTTP client, or follows a redirect by hand is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits undici 874a2794; reqwest 03db63a; go 6783377295; aiohttp 8b10afd4, 420599a8; urllib3 adb358f, 01cd60b -- in JavaScript, Rust, Go and Python -- read 2026-12-23.

A client that follows redirects sends your headers to an address that a server chose. Most clients
remove `Authorization` and `Cookie`. None of these removes a header with a name of your own.

What the second server received, after a redirect to another port of the same host:

| Client | `Authorization`, `Cookie` | `X-Api-Key` |
|---|---|---|
| Node 24 `fetch`, undici 8, axios 1.23, got 16, reqwest 0.13, curl 8.18 | removed | **sent** |
| requests 2.34, urllib3 2.8, aiohttp 3.14, httpx 0.29 when told to follow | removed | **sent** |
| Go 1.27 `net/http`, Python 3.14 `urllib.request`, node-fetch 3.3 | **sent** | **sent** |

* **Turn redirects off for calls that carry a secret.** An API seldom needs them: `redirect: 'manual'`,
  `CheckRedirect` with `http.ErrUseLastResponse`, `Policy::none()`, `allow_redirects=False`. Treat a
  3xx as an answer to look at.
* **If you must follow, compare the origin: scheme, host and port.** The same host on another port, or
  `http` after `https`, is another origin. aiohttp and reqwest had each missed one of them. Go compares
  the host name only, and lets a subdomain count as the same.
* **Once removed, keep it removed.** Go brought the header back at the second redirect in a chain.
* **Prefer `Authorization` to a header of your own**, since clients know to remove it.
* **Name your own headers where the client lets you**: `stripHeadersOnCrossOriginRedirect` in undici's
  redirect interceptor, `sensitiveHeaders` in axios. `set_sensitive` in reqwest only hides a value from logs.
* **Compare names without regard to case**, and in every form in which headers can be given.
* **Remember what is not a header**: a key in the URL, a client certificate, the proxy's password. After a
  307 or 308 the body is sent again, to the new origin too.
* **Test with two local servers on two ports**, and print what the second one received.

Failure-mode check: **if this server answered with a redirect to a host of its choice, which secret
would arrive there?**

The proxy form of "who am I talking to" is `[R:a-forwarded-address-is-a-claim]`.

## Allow named origins to read your answers, and never mistake CORS for access control [R:a-cross-origin-grant-names-its-origins]

> Partly held by lint:clippy::disallowed_methods + lint:cors-any-origin-js + pack-test:blackbox:a-cross-origin-grant-names-its-origins where the controls pack is installed; an origin compared with a loose pattern, and a grant made by the proxy is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0423 + lint:forwarded-header-read-js + pack-test:blackbox:a-forwarded-address-is-a-claim where the controls pack is installed; links and logs that use the `Host` header, and a wrong list of proxies is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits hono 41adbf5 -- read 2026-12-23, for what was added that day.

A header is text from whoever is at the other end. `X-Forwarded-For: 127.0.0.1` costs an attacker
nothing, and defeats an allowlist that believes it.

* **Trust it only if the connection itself comes from your proxy.** Compare the peer's address with a
  configured list, and ignore the header otherwise.
* **Count from the right.** Each proxy appends the address that it saw, so with one trusted proxy the
  last entry is true and everything before it is a claim. The first entry is the easiest to forge. Hono
  took the first one behind an AWS load balancer, which appends.
* **Have the proxy overwrite the header, not append**, where it is the only one, and make sure that
  the service cannot be reached around it.
* **Make the two different types**: `PeerAddr` from the socket, `ClientAddr` from a function that has
  checked the peer. Rate limits and logs take the second.
* **Build links from a configured address, never from `Host`.** A password-reset mail built from it
  sends the token to whoever wrote the header.
* **An address is not an identity.** Many users share one, and one user has many. It is good for
  limits, and not for access.
* **A header that carries a user name from an identity proxy** is the same claim with more at stake.
  Verify the signed form that the proxy offers. The proxy's own part is
  `[R:a-proxy-removes-the-headers-it-sets]`.

Failure-mode check, for each header read: **what happens if I send it myself with curl?**

## GET and HEAD change nothing, because browsers, caches and crawlers send them unasked [R:a-get-changes-nothing]

> Partly held by type:E0061 + type:TS2673 + pack-test:blackbox:a-get-changes-nothing where the controls pack is installed; a function that changes something and does not ask for the proof of a changing request is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0423 + pack-test:work_goes_on_when_its_client_leaves + pack-test:blackbox:a-handler-stops-when-its-client-leaves where the controls pack is installed; a process that dies between two steps is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0277 + lint:page-by-offset-js + pack-test:blackbox:a-list-comes-in-pages where the controls pack is installed; a query that reads every row before the page is cut is held by this instruction alone, and without the pack so is the whole rule.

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

## A server on localhost checks Host and Origin, because every web page can reach it [R:a-local-server-checks-host-and-origin]

> Partly held by lint:dev-server-for-everybody + pack-test:blackbox:a-local-server-checks-host-and-origin where the controls pack is installed; debug ports and WebSockets of a tool that no test reaches is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits vite bd896fb5f; next.js 7985900ab7; playwright 40d39ac89; deno 85a2842c6 -- read 2026-12-23; the Fetch standard, on when Origin is sent.

"It only listens on 127.0.0.1" keeps other machines out. The browser is on this machine, and it runs the
code of every site you visit.

```js
const HOSTS = new Set(["localhost:5173", "127.0.0.1:5173"]);
const ORIGINS = new Set([...HOSTS].map((h) => `http://${h}`));
const own = (req) => HOSTS.has(req.headers.host)
  && (req.headers.origin === undefined || ORIGINS.has(req.headers.origin));

server.on("request", (req, res) => { if (!own(req)) { res.writeHead(403).end(); return; } serve(req, res); });
server.on("upgrade", (req, socket) => { if (!own(req)) { socket.destroy(); return; } accept(req, socket); });
```

* **Check `Origin` on a WebSocket.** The same-origin policy does not cover it: without the check, a page on
  another site connected and received the messages.
* **Check `Host` on every request.** A site can point its own name at 127.0.0.1 after the page has loaded.
  The browser then sees one origin and lets the page read all. The `Host` header still has that name.
* **Compare whole values**, with the port, against a short list.
* **A GET from another site often has no `Origin`.** In Edge an `<img>` and a `no-cors` fetch both passed the
  function above. So change nothing on a GET, and refuse `Sec-Fetch-Site: cross-site` at an address that acts.
* **Never answer `Access-Control-Allow-Origin: *`** from a tool that reads files or runs commands.
* **Ask for a token as well where the server can act**: a random one made at start, in the address that
  the tool prints. A program that is not a browser can send any header.
* **Bind to 127.0.0.1**, and make `0.0.0.0` a thing that the user has to ask for.

Failure-mode check: **if a page on another site opens a socket to this port, what does it get?**

What a grant to another site means is `[R:a-cross-origin-grant-names-its-origins]`.

## Judge the path that the router will use, not the text that arrived [R:a-path-has-one-form-before-it-is-judged]

> Partly held by lint:raw-path-decides-js + pack-test:blackbox:a-path-has-one-form-before-it-is-judged where the controls pack is installed; a check made in the proxy, and paths that the test does not name is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits caddy 4ec5a5c3; astro bf9e6f9c1, 492e95f87, f38dec76a; vault e1c728322; consul d9206fc7e, 17874a546; keycloak 725d8aec32, 372cbab5c3; authelia 664d65d7f; vite 813ddd615; fasthttp 634ef44; authentik a751bc2b9; envoy 0aea250f89 -- read 2026-12-23.

One path has many spellings. If the check reads one and the router another, the difference is a way in.

```js
app.use((req, res, next) => (req.path.startsWith("/admin") ? requireAdmin(req, res, next) : next()));
app.get("/admin", handler);          // Express 5: GET /ADMIN is routed here, without the check

app.get("/admin", requireAdmin, handler);   // the check belongs to the route, and cannot miss it
```

Fastify 5 is exact about capitals and decodes the path: a check on `req.url` let `/%61dmin` pass.

* **Attach the check to the route**, or to the router that holds the protected ones. Then the matched
  route decides, and no text is compared.
* **Where one check must see all requests, ask the framework for the matched route**, such as
  `request.routeOptions.url` in Fastify, and refuse a request that matched none.
* **Bring the path to one form once, and pass that form on**: decode one time, resolve `.` and `..`, join
  double slashes. Decoding again further in gives `%252e` a second chance.
* **Refuse what has no good reason**: an encoded slash, a backslash, a zero byte, a path that still
  contains `..`. Where an id may hold a slash, as in `group%2Fproject`, split the path first and decode each
  part once.
* **A proxy and the service behind it are two readers.** A rule in the proxy for `/admin` protects only
  the spellings that the proxy knows, so the service checks again.
* **Decide what `;` means.** Some servers read `/admin;x` as `/admin` with a parameter. Envoy's router could
  ignore the parameter while its access check still saw it.
* **A file path is resolved and then compared** with the root that it must stay in, after links
  (`[R:a-file-tool-checks-the-path-after-its-links]`).
* **Test each rule with the other spellings**: `/ADMIN`, `/%61dmin`, `//admin`, `/x/../admin`, `/admin/`.

Failure-mode check: **do the check and the router read the same value, or two spellings of it?**

The same for a user name is in `[R:authorization-is-per-object-and-fails-closed]`.

## Delete a client's copy of every header your proxy sets, in every spelling [R:a-proxy-removes-the-headers-it-sets]

> Partly held by lint:reverse-proxy-director-go + pack-test:blackbox:a-proxy-removes-the-headers-it-sets where the controls pack is installed; a way to the service that goes round the proxy is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits traefik 61b5bc4a, 51f6b043, b386964a, 108a5264; caddy 09630fa5, 947087ca; authentik e9347e88e; oauth2-proxy 14fd934; haproxy 8e581c25e -- read 2026-12-23.

The service behind the proxy trusts `X-Remote-User`. So it matters who else can write it.

```text
the client sends                      the service reads HTTP_X_REMOTE_USER
X-Remote-User: root                   ann          (the proxy set its own)
X_Remote_User: root                   ann, root    (another header until the names are changed)
Connection: X-Remote-User             nothing      (with Director: the proxy then deleted its own)
X-Remote-User: root, not signed in    root         (nothing to set, so nothing was removed)
```

* **Delete first, always, and then set.** Do it also for the request that has no user, and on the paths that
  skip sign-in.
* **Drop every header with an underscore in its name.** CGI, WSGI and PHP turn `-` and `_` into the same
  character. HAProxy and authentik drop them. Caddy found that a dot does it too.
* **Handle `Connection` before you set yours.** It names headers to remove, and it comes from the client. In
  Go use `Rewrite`, which does so. `Director` runs before the removal.
* **Compare names without regard to case**, also in a map that somebody filled directly.
* **Do it at the outer edge for every trusted name**, not only for those that this route uses.
* **Close the way round.** The service must be reachable only through the proxy.

Failure-mode check: **what does the service see if I send this header myself, in capitals, with underscores,
and signed out?**

The reading side is `[R:a-forwarded-address-is-a-claim]`.

## A request becomes a domain type before the handler runs, and unknown fields are refused [R:a-request-is-parsed-before-the-handler]

> Partly held by lint:clippy::disallowed_types + lint:body-without-schema-js + pack-test:blackbox:a-request-is-parsed-before-the-handler where the controls pack is installed; a request type of plain strings and numbers whose range the handler checks is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0061 + pack-test:blackbox:a-retried-request-acts-once where the controls pack is installed; a key that is stored outside the transaction of the effect, and the call to a partner is held by this instruction alone, and without the pack so is the whole rule.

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

## A return address is parsed, compared by origin and sent back whole [R:a-return-address-is-parsed-before-it-is-followed]

> Partly held by type:TS2345 + pack-property:whatever_is_given_the_browser_stays_on_our_site + pack-test:blackbox:a-return-address-is-parsed-before-it-is-followed where the controls pack is installed; a `Location` header written by hand, on a page that the test does not name is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits gitea 9aaaf980f, 801843b01; oauth2-proxy ee5662e, 289a6cc; react-router c291048f; express 0867302d, 0b746953; authelia 42581dfe9; grafana be022d4239; casdoor 29897dda; mattermost 9d72bbfbd; metabase ebe2b8726f -- read 2026-12-23.

`/login?next=/orders` is safe only while the value stays on your site. A browser reads an address more
freely than your check does.

```js
const looksLocal = (s) => s.startsWith("/") && !s.startsWith("//");
looksLocal("/\\evil.example");      // true, and a browser goes to https://evil.example/
looksLocal("/\t/evil.example");     // true, and so does this one: tabs and newlines are removed

function safeReturn(base, given) {
  if (!URL.canParse(given, base)) return new URL("/", base).href;
  const to = new URL(given, base);
  const own = to.origin === base.origin && to.protocol === base.protocol;
  return own ? to.href : new URL("/", base).href;
}
```

* **Parse with the rules that the browser uses**, the WHATWG URL standard, against your own address.
  Compare the whole origin.
* **Send the parsed `href`, never the text you were given** and never only its path. The path of
  `/.//evil.example` is `//evil.example`, which is another site.
* **Do not repair the check with one more prefix.** oauth2-proxy, gitea and Express each came back to
  theirs for another spelling.
* **Compare the scheme as well.** The origin of `javascript:` is `null`, but the origin of
  `blob:https://own.example/1` is `https://own.example`, so the origin alone lets it through.
* **Take `base` from the configuration**, not from the `Host` header.
* **For a fixed set of places, accept a name and not an address**: `next=orders`.
* **Give the result a type** that only this function makes, and let `redirect` accept nothing else.

Failure-mode check: **if `next` is a slash, a backslash and another host, where does the browser go?**

The exact match that OAuth needs is `[R:an-oauth-client-uses-pkce-and-exact-redirects]`. The address in
`Host` is `[R:a-forwarded-address-is-a-claim]`.

## Before a server fetches an address from a user, check the address it connects to [R:a-server-checks-the-address-it-connects-to]

> Partly held by lint:clippy::disallowed_methods + lint:fetch-of-request-value-js + pack-test:blackbox:a-server-checks-the-address-it-connects-to where the controls pack is installed; an address read from the database and fetched with another client is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits gitea f69e15afe, 97078b96c, 9e84deb96; mattermost 5d787969c; cal.com ad791f8ea; better-auth e64ff720f, 9247cb852; casdoor 128e73b6, 5734a7ed; directus 3c7f0e799 -- read 2026-12-23.

A webhook, a picture by address, a feed or an import makes your server a client. From where it stands it
can reach `localhost`, the private network and the cloud's metadata service.

A list of forbidden host names (`localhost`, `127.0.0.1`) let all of these reach the machine itself:

```text
http://localhost./            a dot at the end
http://[::ffff:127.0.0.1]/    IPv4 written as IPv6
http://[::]/                  the unspecified address
http://localtest.me/          a public name that resolves to 127.0.0.1
```

* **Check the IP address at the moment of connecting**, in the resolver hook of the HTTP client: the
  `lookup` option in Node, `Dialer.Control` in Go. A check before the request can get another answer from
  DNS than the request does.
* **Check a literal address as well.** Node does not call `lookup` for `http://127.0.0.1/`, so the hook alone
  lets it through.
* **Refuse by range, and in both families**: loopback, private, link-local, shared (100.64.0.0/10),
  multicast and unspecified. Use a library type for it, such as `net.BlockList`, which also reads
  `::ffff:127.0.0.1`. It does not read the IPv4 address in `64:ff9b::7f00:1` or `2002:7f00:1::`, so refuse
  `64:ff9b::/96` and `2002::/16` too.
* **Behind an HTTP proxy, check in the proxy.** The hook in your process sees only the proxy's own name.
* **Check every redirect**, or follow none. A check that runs at each connection does it by itself.
* **Where the partners are known, allow those and refuse the rest.** That list is short and stays true.
* **Give this client nothing of yours**: no cookies, no internal headers, a short limit for time and size.
* **Do not send the answer or the error back in full.** The difference between "refused" and "timed out"
  is a map of your network.
* **Put a firewall behind it.** A service that fetches for users needs no route to the metadata address.

Failure-mode check: **if this name resolves to 127.0.0.1, or redirects there, which line refuses it?**

Credentials on a redirect are `[R:a-credential-stays-with-its-origin]`. Limits are
`[R:every-request-has-a-limit]`.

## A server that is told to stop stops accepting, finishes what it has, and gives up after a limit [R:a-server-finishes-what-it-accepted]

> Partly held by lint:clippy::disallowed_methods + pack-test:blackbox:a-server-finishes-what-it-accepted where the controls pack is installed; the readiness check, and the time that the platform gives before it kills is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0061 + pack-test:blackbox:a-shared-cache-keys-on-all-that-shaped-the-answer where the controls pack is installed; a header that was read and not named, and cache rules set in the proxy is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits undici cb75bbb3, 26c42c25, 270a8639; django 6e365f8d01, c0b7e5e4e4; netty f4081c5e9; deno 74ddcdd4e -- two of them with CVE numbers -- read 2026-12-23; extended from commits hono 568c2ec; directus 9b82d1284; next.js 7bb8889792, read 2026-12-23.

A cache answers the question "is this the same request?" with a key. Whatever changed the answer and is
not in the key makes two different requests look the same.

```http
Cache-Control: private, no-store      personal: a page for one signed-in user
Vary: Origin, Accept-Encoding         shared: these headers changed the answer
```

* **Mark a personal answer `private` or `no-store`** at the place that knows who is signed in. Make it the
  default for every route behind a login.
* **Do not count on the cache to see that a request was personal.** No cache keys on `Cookie` by itself.
  With `max-age=60` and no `private`, nginx 1.28 and undici 8 gave Alice's page to Bob. For a request with
  `Authorization`, nginx did the same. RFC 9111 3.5 forbids it unless the answer says `public`,
  `s-maxage` or `must-revalidate`, so those words on a personal answer share it.
* **Never store an answer that sets a cookie**, in a shared cache, whatever its other headers say.
  RFC 9111 7.3 lets a cache do it, so mark such an answer `private` or `no-store` yourself.
* **Name in `Vary` each request header that you read** to build the answer: `Origin`, `Accept-Language`,
  `Accept-Encoding`. Do it on every branch. Netty had left it out on one of three.
* **Do not build a stored answer from a header that is not in the key.** One request with a false
  `X-Forwarded-Host` then puts its link in everyone's page.
* **In a server process, undici's cache of type `private` is shared** by all the users you fetch for.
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

> Partly held by type:E0451 + type:TS2673 + pack-test:blackbox:a-signed-in-user-is-a-type where the controls pack is installed; a handler that asks for no user, on a route missing from the test's list is held by this instruction alone, and without the pack so is the whole rule.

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

## Limit the bytes that come out of the decompressor, not only those that go in [R:a-size-limit-counts-the-unpacked-bytes]

> Partly held by lint:unpacked-without-limit-go + lint:unpacked-without-limit-js + pack-test:blackbox:a-size-limit-counts-the-unpacked-bytes where the controls pack is installed; archives, images, WebSocket and gRPC messages, and answers that a client unpacks is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits undici 7aac7f12; grpc-go 761e655b; tonic c1e6206; vector 3162ed1a2; urllib3 24d7b67; gitea 4f1f6d777; okhttp 84a028d8 -- read 2026-12-23.

Two hundred million zero bytes are 194,421 bytes of gzip. A limit on the request sees the second number.

```go
body := http.MaxBytesReader(w, r.Body, 1<<20)            // 98,040 bytes arrived: passes
z, _ := gzip.NewReader(body)
io.Copy(dst, z)                                          // 50,000,000 bytes, no error

n, err := io.Copy(dst, io.LimitReader(z, 1<<20+1))       // stops at 1,048,577
if n > 1<<20 { /* refuse */ }
```

* **Put a second limit after the decompressor**, and count while reading. A check on the finished buffer
  comes too late.
* **Read one byte more than the limit**, so that "too large" and "exactly full" are different.
* **Limit the number of encodings.** `Content-Encoding: gzip, gzip, gzip` multiplies each time. urllib3
  stops at five.
* **Do the same in a client.** Go's unpacks a gzip response by itself, and then the length it reports is
  unknown.
* **Look for the hidden ones**: a gRPC message, a WebSocket frame, a compressed token, a zip entry, a PNG.
* **For an archive, limit the total and the number of entries.** The sizes in its directory are claims.

Failure-mode check: **how many bytes can one request of the allowed size become?**

The other limits are `[R:every-request-has-a-limit]`.

## The status code tells the client whether to fix the request, to try again, or to give up [R:a-status-says-who-must-act]

> Partly held by type:E0004 + lint:ok-with-an-error-inside-js + pack-test:blackbox:a-status-says-who-must-act where the controls pack is installed; whether a new error is mapped to the right status is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0277 + pack-test:blackbox:an-answer-is-not-the-database-row where the controls pack is installed; a database type that somebody marks as fit to send is held by this instruction alone, and without the pack so is the whole rule.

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

> Partly held by type:E0308 + lint:error-text-in-answer-go + pack-test:blackbox:an-error-answer-hides-the-cause where the controls pack is installed; a cause that passes through a variable, in a failure that no test causes is held by this instruction alone, and without the pack so is the whole rule.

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
* **Answer the same for "no such user" and "wrong password"**, and in about the same time
  (`[R:an-answer-does-not-say-who-has-an-account]`).
* **Catch a panic at the edge**, with `tower_http`'s `CatchPanicLayer`, so that the client gets a 500
  and not a closed connection. Then count it as a bug.

Failure-mode check, for each error response: **which words in it came from a library?**

## Serve an uploaded file so that a browser cannot run it on your origin [R:an-uploaded-file-is-not-a-page-of-yours]

> Partly held by pack-test:blackbox:an-uploaded-file-is-not-a-page-of-yours where the controls pack is installed; files that a storage service or the proxy serves at another address is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits discourse 772f611f49; casdoor 4e2f98c0; cal.com 821bd37b3; authentik 418998199; gitea 682632157 -- read 2026-12-23.

An SVG image is a document, and it may contain a script. Opened by its address, it runs with the origin that
served it.

```text
Content-Type: image/svg+xml                                         the script ran
  ... and X-Content-Type-Options: nosniff                           the script ran
  ... and Content-Security-Policy: default-src 'none'; sandbox      it did not
no Content-Type, and HTML in the body                               the script ran
  ... and X-Content-Type-Options: nosniff                           it did not
```

* **Send all three with each upload**: a `Content-Security-Policy` with `sandbox`, `X-Content-Type-Options:
  nosniff`, and a `Content-Type` from your own list. Each stops something that the others do not. The policy
  on a file did not stop a page from loading it with `<script src>`: only a type that is not a script's,
  together with `nosniff`, did.
* **Send `Content-Disposition: attachment`** for whatever need not be shown.
* **Serve uploads from another domain** where you can, one that has no cookies.
* **Change an image to PNG or JPEG** where the picture is all you want. An SVG cleaner has to be right about
  everything.
* **Decide the type from the content, on the server.** The name and the type in the upload are the client's
  words.
* **Set the headers at the place that serves the files.** Middleware in the application does not see what
  the proxy or the storage service sends.

Failure-mode check: **if I upload an SVG with a script and open its address, whose cookie does it have?**

## Every request is limited in size, time and number before any work is done for it [R:every-request-has-a-limit]

> Partly held by lint:clippy::disallowed_methods + lint:server-without-limits-go + pack-test:blackbox:every-request-has-a-limit where the controls pack is installed; a limit for each client, and work that one small request makes large is held by this instruction alone, and without the pack so is the whole rule.

```rust
let app = routes
    .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
    .layer(TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, REQUEST_LIMIT));
```

* **Size.** Axum's 2 MiB default holds for extractors such as `Json` and `Bytes`. A handler that takes
  the raw `Request` or streams the body has none, and `tower_http`'s `RequestBodyLimitLayer` covers
  both. Set it near what the route needs.
* **Inner sizes as well.** A small body can ask for much: a list of 100,000 IDs, a page size of a
  million, a deeply nested document. Put the maximum in the type. A compressed body needs a second limit,
  after it is unpacked (`[R:a-size-limit-counts-the-unpacked-bytes]`).
* **Time.** Axum sets none. A `TimeoutLayer` drops the handler, so read
  `[R:a-handler-stops-when-its-client-leaves]` first.
* **Number.** Limit requests in progress, and refuse beyond that with 503. A fast refusal keeps the
  service alive, and a growing queue does not.
* **Per client.** Limit the expensive and the guessable -- login, search, export -- by account and by
  address, with 429 and `Retry-After`.
* **Header and idle time** are the reverse proxy's part, if there is one. Know whether it sets them.

Failure-mode check, for each route: **what is the most that one request may cost, and which line says
so?**

<!-- relearn:generated v0.8.1 sha256=04bebc882479a2209f818eda79867331f6eac42baf87ac1dcc05b63186b94604 rules=R:a-credential-stays-with-its-origin,R:a-cross-origin-grant-names-its-origins,R:a-forwarded-address-is-a-claim,R:a-get-changes-nothing,R:a-handler-stops-when-its-client-leaves,R:a-list-comes-in-pages,R:a-local-server-checks-host-and-origin,R:a-path-has-one-form-before-it-is-judged,R:a-proxy-removes-the-headers-it-sets,R:a-request-is-parsed-before-the-handler,R:a-retried-request-acts-once,R:a-return-address-is-parsed-before-it-is-followed,R:a-server-checks-the-address-it-connects-to,R:a-server-finishes-what-it-accepted,R:a-shared-cache-keys-on-all-that-shaped-the-answer,R:a-signed-in-user-is-a-type,R:a-size-limit-counts-the-unpacked-bytes,R:a-status-says-who-must-act,R:an-answer-is-not-the-database-row,R:an-error-answer-hides-the-cause,R:an-uploaded-file-is-not-a-page-of-yours,R:every-request-has-a-limit -- DO NOT EDIT; regenerate with `relearn build` -->
