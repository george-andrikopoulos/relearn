+++
tag = "R:a-page-states-what-it-may-load"
title = "A page names the sources it may load and run, so that injected code does nothing"
error_class = "Loading scripts, fonts and styles from wherever is convenient, with inline handlers that rule out a content policy, so that one injected tag or one changed file at a third party runs with the user's rights"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/inline-script + lint:require-sri + pack-test:html/csp.mjs", uncovered = "a page whose header no test reads, and an allowed host that serves what an attacker wants", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. In Edge 159, under `script-src` with a hash that did not match, an inline script did not run; without a policy, HTML inserted through `innerHTML` ran its `onerror`."
+++

```http
Content-Security-Policy: default-src 'self'; script-src 'self'; object-src 'none';
  base-uri 'none'; frame-ancestors 'none'; form-action 'self'
```

This is the second defence. The first is that text never becomes markup
(`[R:text-never-becomes-html]`, and a template engine that escapes by default).

* **Never add `'unsafe-inline'` for scripts.** It allows exactly what an attacker inserts. Use files, or
  a new nonce for each response, or a hash.
* **So write no `onclick=".."` and no `javascript:` address.** Neither works under a policy that helps.
* **Start with `Content-Security-Policy-Report-Only`**, read the reports, then enforce.
* **Send it as a header.** In a `<meta>` tag it works too, but not for `frame-ancestors`, and not for what
  comes before the tag.
* **Host libraries yourself**, at a fixed version. A script from elsewhere needs `integrity` and
  `crossorigin`, and then cannot change unnoticed.
* **Load scripts with `defer`** or as modules, so that they wait for the page and do not hold it up.
* **Send `X-Content-Type-Options: nosniff`** and a `Referrer-Policy`.
* **A report made to be sent as one file loads nothing.** Embed its styles and images, so that it opens
  offline and tells nobody that it was opened.

Failure-mode check: **if an attacker could add one tag to this page, what would it be able to do?**
