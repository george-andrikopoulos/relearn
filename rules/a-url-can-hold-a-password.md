+++
tag = "R:a-url-can-hold-a-password"
title = "Remove the password from a URL before it is logged or put in an error"
error_class = "Logging a connection string or a URL whole, or printing a library's error that quotes it, so the password or the token inside it is copied to the log"
home = { kind = "domain", name = "disclosure" }
created = "2026-12-23"
origin = "codified"
source = "Commits uv f0f6418cc; celery 30649dbd; dbmate 11c251b, 7f13893; gitleaks 7a6183d; mattermost dacac2e3e; gitea 03fce8f3d; pip 9eccfae10; litellm 1ac9cb2a1d -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Address + lint:clippy::disallowed_types[url::Url] + pack-property:FuzzShown", uncovered = "whether an address kept as text, or a library's error, is printed", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Eight projects had fixed it, and dbmate twice. The examples ran on Go and Python 3.14."
+++

A URL looks like an address, and people log addresses. This kind carries its own key.

```go
u, _ := url.Parse("https://ci:s3cret@git.example/x?token=abc")
fmt.Println(u)                                        // https://ci:s3cret@git.example/x?token=abc
fmt.Println(u.Redacted())                             // https://ci:xxxxx@git.example/x?token=abc
_, err := url.Parse("postgres://app:s3cret%zz@db/shop")
fmt.Println(err)                                      // parse "postgres://app:s3cret%zz@db/shop": ...
```

* **Parse the URL and rebuild it without the secret.** A pattern is fooled: `://[^:]+:[^@]+@` on the
  password `p@ss` left `ss` in the log.
* **Deal with the query as well.** `Redacted` left `token=abc`. A signed URL has its signature there.
* **Drop the user name too.** A token often stands in its place: `Redacted` printed `https://TOKEN@git.example`
  whole.
* **When it does not parse, print none of it.** The parse error quotes the text, and an odd character in a
  password is one reason for that error.
* **Do not pass on a driver's or an HTTP client's error unread.** Go's client hides the password in its
  error and keeps the query.
* **Log the parts you need**: host, port, database name.

Failure-mode check: **if the password contained `@` or `%`, what would this line print?**

Masking known values everywhere is `[R:a-mask-knows-one-spelling]`.
