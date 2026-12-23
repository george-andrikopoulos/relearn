+++
tag = "R:text-never-becomes-html"
title = "Text enters a page through textContent, never through innerHTML"
error_class = "Building HTML by joining strings and assigning it to `innerHTML`, `insertAdjacentHTML`, `document.write` or a framework's raw-HTML escape hatch, or letting outside text choose a link's address, so that a name or a comment containing markup runs as script in every reader's session"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:no-unsanitized/property + lint:no-unsanitized/method + lint:relearn/address-is-safe", uncovered = "raw HTML in Vue and Svelte templates, and HTML joined on a server", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. Written from how browsers parse markup. It was not run, because Node has no page."
+++

Markup parsed from a string cannot tell your tags from the user's. A script in a page acts as the
person who is signed in.

```js
row.innerHTML = `<td>${user.name}</td>`;   // the name <img src=x onerror=steal()> runs

const cell = document.createElement("td");
cell.textContent = user.name;               // always text
row.append(cell);
```

* **Use `textContent`, or the framework's ordinary interpolation**, which does the same.
* **Search for the ways around it**: `innerHTML`, `outerHTML`, `insertAdjacentHTML`,
  `dangerouslySetInnerHTML`, `v-html`, `{@html}`. Each use needs a reason beside it.
* **Where rich text is the feature, sanitise it** with a maintained library such as DOMPurify, at the
  point where it is inserted, and never with a regular expression.
* **An address is code too.** A `javascript:` link runs when clicked. Parse with `new URL` and allow
  only `https:`, `http:` and `mailto:`.
* **JSON inside a `<script>` element ends at `</script>`**, wherever it occurs in the data. Escape `<`
  as `\u003c`.
* **Add a Content Security Policy** that refuses inline script. It is the second barrier, for the use
  that was missed.
* **Better, let the browser refuse the string.** With the policy `require-trusted-types-for 'script'`,
  `innerHTML`, `insertAdjacentHTML` and `document.write` throw a `TypeError` when they are given text.
* **Check a message's sender.** A `message` handler compares `event.origin` with the one it expects
  before reading the data.

It is `[R:a-value-is-bound-never-spliced]` for a page instead of a query.

Failure-mode check, for each place that text reaches the page: **what happens if it is
`<img src=x onerror=alert(1)>`?**
