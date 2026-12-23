+++
tag = "R:a-secret-is-compared-in-constant-time"
title = "Compare a secret with a function that takes the same time for every wrong answer"
error_class = "Comparing a token, signature or code with ==, which stops at the first difference, so that the time of a refusal tells how much of a guess was right"
home = { kind = "domain", name = "iam" }
created = "2026-12-23"
origin = "codified"
source = "Commits casdoor 5b3bc2b9; better-auth ed7b6c9ac; authelia c310049fa; authentik b32f33b6f, 28a07c7eb; oauth2-proxy ad57a93; mattermost 414fadb35; grafana 053868f593; jose 96b2d47; keycloak ecb3abbf3f; hono 91def7ca; node-oidc-provider 7d964caa -- read 2026-12-23"
status = { kind = "partial", by = "type:E0369 + type:TS2367 + lint:secret-compared-py + lint:secret-compared-php", uncovered = "a secret kept as plain text under a name that does not say so, and a search in a set of secrets", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Ten projects had fixed it, and node-oidc-provider had repaired a padding that counted characters. The behaviour of timingSafeEqual was run on Node 24, and the Rust type in a compiler. No timing attack was run."
+++

`==` stops at the first character that differs. A caller who can ask many times can learn from the time.

```js
import { createHmac, randomBytes, timingSafeEqual } from "node:crypto";
const KEY = randomBytes(32);
const mac = (s) => createHmac("sha256", KEY).update(s).digest();
const same = (given, expected) => timingSafeEqual(mac(given), mac(expected));
```

* **Use the library's function**: `timingSafeEqual` in Node, `hmac.compare_digest` in Python,
  `subtle.ConstantTimeCompare` in Go, `MessageDigest.isEqual` in Java, the `subtle` crate in Rust.
* **In Python, pass bytes.** `hmac.compare_digest` raises `TypeError` for a `str` that is not ASCII, so a
  strange token becomes a 500.
* **Hash both sides first.** Node's function throws when the lengths differ, and an error for a wrong
  length is an answer of its own. Go's returns at once.
* **Do not pad to an equal length by hand.** With a buffer sized by `string.length`, "éa" was equal to "éb".
  Count bytes, or let the hash do it.
* **Better, never compare.** Store the hash of a token and look it up by that hash. For a MAC or a password,
  call the library's `verify`.
* **Give an unknown user the same work.** If a missing account skips the password hash, the time says who is
  registered. Hash against a fixed dummy.
* **Give a secret a type without equality.** In Rust, a `Secret` with no `PartialEq` makes `a == b` a compile
  error (E0369), and one method `matches` does the right thing.

Failure-mode check: **for each `==` with a secret on one side: who may call it, and how often?**

Storing only the hash is also in `[R:a-one-time-code-is-spent-in-one-step]`.
