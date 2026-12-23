+++
tag = "R:a-page-starts-with-five-lines"
title = "Every page states its doctype, language, encoding, viewport and title"
error_class = "Generating a page that begins at its content, so that the browser lays it out by the rules of the nineties, guesses the encoding, shrinks it on a phone and reads it aloud in the wrong language"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/page-start + pack-test:page/start", uncovered = "a `lang` or a title that is present and wrong", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. In Edge 159 a page without a doctype reported `BackCompat`, the quirks mode, and one with it `CSS1Compat`."
+++

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Orders, September 2026 -- Example Ltd</title>
</head>
```

| Without it | What happens |
|---|---|
| doctype | quirks mode: other box sizes and line heights than the ones you tested |
| `lang` | the wrong voice reads it, and the wrong hyphenation and translation are offered |
| `charset`, within the first 1024 bytes | "caf&#233;" can become two wrong characters |
| `viewport` | a phone draws a page about 980 pixels wide and shrinks it |
| `title` | the tab, the bookmark and the search result have no name |

* **Put the particular part of the title first.** A tab shows about twenty characters.
* **Never add `user-scalable=no` or `maximum-scale=1`.** It takes zooming from those who need it.
* **Mark a passage in another language** with its own `lang`.
* **Send the encoding in the header as well**: `Content-Type: text/html; charset=utf-8`.
* **Generated reports are pages too.** They are the ones that usually lack these lines, since nobody opens
  them on a phone before sending them.

Failure-mode check, for each template: **do these five come from one shared place, or from memory?**
