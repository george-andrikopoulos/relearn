+++
tag = "R:a-return-address-is-parsed-before-it-is-followed"
title = "A return address is parsed, compared by origin and sent back whole"
error_class = "Checking a next or return_to value with a prefix test and then redirecting to the text itself, so that a link to your own sign-in page sends the user to another site"
home = { kind = "domain", name = "http-api" }
created = "2026-12-23"
origin = "codified"
source = "Commits gitea 9aaaf980f, 801843b01; oauth2-proxy ee5662e, 289a6cc; react-router c291048f; express 0867302d, 0b746953; authelia 42581dfe9; grafana be022d4239; casdoor 29897dda; mattermost 9d72bbfbd; metabase ebe2b8726f -- read 2026-12-23"
status = { kind = "partial", by = "type:TS2345 + pack-property:whatever_is_given_the_browser_stays_on_our_site + pack-test:blackbox:a-return-address-is-parsed-before-it-is-followed", uncovered = "a `Location` header written by hand, on a page that the test does not name", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects had repaired a check that let another site through: gitea, oauth2-proxy, react-router, mattermost and metabase. Four others had fixed a nearby case. The addresses below were run through the URL class of Node 24, and the function through 50,000 generated ones."
+++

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
