+++
tag = "R:a-get-changes-nothing"
title = "GET and HEAD change nothing, because browsers, caches and crawlers send them unasked"
error_class = "Performing an action behind a GET link -- delete, confirm, unsubscribe, log out -- so that a link preview, a mail scanner, a prefetching browser or another site's image tag performs it"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0061 + type:TS2673 + pack-test:blackbox:a-get-changes-nothing", uncovered = "a function that changes something and does not ask for the proof of a changing request", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. Codified from RFC 9110, section 9.2.1, on safe methods."
+++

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
