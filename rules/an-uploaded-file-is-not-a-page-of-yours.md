+++
tag = "R:an-uploaded-file-is-not-a-page-of-yours"
title = "Serve an uploaded file so that a browser cannot run it on your origin"
error_class = "Serving a user's SVG or HTML from the application's own origin with nothing to stop its script, so opening the file acts as the person who opens it"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits discourse 772f611f49; casdoor 4e2f98c0; cal.com 821bd37b3; authentik 418998199; gitea 682632157 -- read 2026-12-23"
status = { kind = "partial", by = "pack-test:blackbox:an-uploaded-file-is-not-a-page-of-yours", uncovered = "files that a storage service or the proxy serves at another address", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four projects had fixed it, and gitea had set `nosniff` on every answer. The table was made in Chrome."
+++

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
