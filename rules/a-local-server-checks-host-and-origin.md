+++
tag = "R:a-local-server-checks-host-and-origin"
title = "A server on localhost checks Host and Origin, because every web page can reach it"
error_class = "Running a development server, a debug port or a tool on localhost with no check of Host and Origin, so that any page open in the browser reads its data or gives it commands"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits vite bd896fb5f; next.js 7985900ab7; playwright 40d39ac89; deno 85a2842c6 -- read 2026-12-23; the Fetch standard, on when Origin is sent"
status = { kind = "partial", by = "lint:dev-server-for-everybody + pack-test:blackbox:a-local-server-checks-host-and-origin", uncovered = "debug ports and WebSockets of a tool that no test reaches", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. It was run in Edge 159: a page of another site opened the WebSocket, and a name that resolves to 127.0.0.1 read the JSON."
+++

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
