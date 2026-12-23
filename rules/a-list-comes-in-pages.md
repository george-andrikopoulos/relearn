+++
tag = "R:a-list-comes-in-pages"
title = "Every list has a largest page from its first version, and continues from the last item seen"
error_class = "Returning a whole collection because it is small today, or paging by offset, so that the endpoint grows with the data until it fails, and rows added meanwhile are repeated or skipped"
home = { kind = "domain", name = "http-api" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "type:E0277 + lint:page-by-offset-js + pack-test:blackbox:a-list-comes-in-pages", uncovered = "a query that reads every row before the page is cut", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTTP API set. Adding a limit later changes what existing clients receive, so it is chosen first."
+++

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
