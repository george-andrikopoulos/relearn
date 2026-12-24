+++
tag = "R:a-key-marks-where-each-part-ends"
title = "Build a key from several parts so that each part's end can be seen"
error_class = "Joining several values into one key or one hash without their lengths, so that different sets of values give the same key and one user or one record gets the answer of another"
home = { kind = "domain", name = "input-output" }
created = "2026-12-23"
origin = "codified"
source = "Commits traefik b5ace8eb; opentelemetry-collector 24210a76; pingora 51fb7e7; jaeger 74c1123 -- read 2026-12-23"
status = { kind = "partial", by = "type:house_types::Key + pack-property:a_key_gives_its_parts_back", uncovered = "whether a key joined as plain text marks where each part ends", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four projects had fixed it. In traefik the key was a password followed by a stored secret, so two different pairs could share one running check."
+++

```text
"ab" + "c"   = "abc"
"a"  + "bc"  = "abc"          two different pairs, one key

"2:ab" + "c" and "1:a" + "bc"       the length comes first: always different
```

* **Use a structure as the key where the language allows it.** `struct { a, b string }` in Go and a tuple in
  Rust compare part by part.
* **Where it must be text or bytes, write each length before its value.** Write the number of values too, if
  it can change.
* **A separator works only if no part can contain it.** With `|`, the parts `a|b`, `c` and `a`, `b|c` are one
  key. The collector used a zero byte, and header values can bring one.
* **Do the same for a hash.** Two calls of `write` are one stream of bytes. Rust's `Hash` for `str` adds an
  end mark, and a raw `write(s.as_bytes())` does not.
* **Hashing a joined text does not help.** Equal texts have equal hashes.
* **Take the case seriously where a user picks a part**: a name, a header, a path. That person can choose the
  collision.
* **Say "absent" in another way than "empty".**
* **Test that `("ab", "c")` and `("a", "bc")` give two keys**, and with the separator inside a part.

Failure-mode check: **can I get the parts back from the key alone?** If not, two sets of parts can
share it.

Which values belong in the key at all is `[R:a-shared-cache-keys-on-all-that-shaped-the-answer]`.
