+++
tag = "R:a-path-prefix-ends-at-a-separator"
title = "Test whether one path lies under another part by part, because /tenant1 is also the start of /tenant1234"
error_class = "Deciding with a plain string prefix that a path lies in a folder or belongs to an account, so that a sibling whose name only begins the same way is let in, listed or served"
home = { kind = "domain", name = "input-output" }
created = "2026-12-23"
origin = "codified"
source = "Commits seaweedfs 05ed5c9a, 29981f8d; rclone f75008de0; fiber edb585be; mimir 226d3818; deno c026afebd -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Folder + pack-property:TestASiblingIsOutside", uncovered = "whether a prefix test on plain texts ends at a separator", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four Go projects and one Rust project had fixed it. In seaweedfs a token for /tenant1 also opened /tenant1234, and the same mistake was fixed two months later in its SFTP server."
+++

```go
strings.HasPrefix("/tenant1234/x", "/tenant1")          // true

func under(p, dir string) bool {                        // both cleaned before
	rest, ok := strings.CutPrefix(p, strings.TrimSuffix(dir, "/"))
	return ok && (rest == "" || rest[0] == '/')
}
```

`under` gave true for `/tenant1` and `/tenant1/a`, and false for `/tenant1234/x`. It also gave the same with
`/tenant1/` as the folder, and true for everything under `/` (Go 1.27).

* **Write the test once, as a function with a name**, and use it for each permission, route and listing.
  seaweedfs repaired one place, and later the next.
* **In Rust, compare `Path` values.** `Path::starts_with` goes part by part and was false here.
  `str::starts_with` was true. They look the same in a call, so check the type.
* **Clean both sides first.** `/tenant1/../b` passes both tests, in Go and in Rust.
  `[R:a-path-has-one-form-before-it-is-judged]` says how.
* **Decide what an empty prefix means.** Here it lets everything in, and it is what an unset setting gives.
  For a permission, refuse it.
* **To open files in one folder, use `os.Root`** (Go 1.24) instead of a test on the text. It also stops links
  that lead out.
* **The same holds for every name with parts**: a host (`evil-example.com` ends with `example.com`), a key in
  a bucket, a topic, a test name.
* **Test with a sibling**: `a` and `ab`, one allowed and one not.

Failure-mode check: **is `/data-old` inside `/data` for this code?**

A redirect target is `[R:a-return-address-is-parsed-before-it-is-followed]`.
