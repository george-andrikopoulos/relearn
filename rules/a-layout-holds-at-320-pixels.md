+++
tag = "R:a-layout-holds-at-320-pixels"
title = "The page works at 320 pixels wide and at 400% zoom, and only wide content scrolls sideways"
error_class = "Building with fixed widths, or letting one long word, table or code block widen the whole page, because flex and grid items refuse by default to become narrower than their content"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-test:page/too-wide + lint:relearn/track-can-shrink + lint:relearn/no-fixed-width", uncovered = "a page or a state that no test opens", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. In Edge 159, in a 200-pixel container, a flex item holding a long line was 476 pixels wide and 200 with `min-width: 0`; a grid column of `1fr` was 455, and 200 as `minmax(0, 1fr)`."
+++

```css
.layout { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1rem; }
.layout > * { min-width: 0; }
.scroll { overflow-x: auto; }        /* around a wide table or code, never around the page */
```

A window 1280 pixels wide at 400% zoom is 320 pixels wide to the page. One rule serves both phones and
people who enlarge.

* **`min-width: auto` is the surprise.** A flex or grid item is never narrower than its longest word or
  its `<pre>`, whatever `overflow` its child has.
* **Let long words break**: `overflow-wrap: anywhere` for addresses, hashes and file names.
* **Limit, and do not fix**: `max-width: 70ch`, `width: min(100%, 60rem)`. Leave the height to the content.
* **Sizes in `rem`** follow the reader's font size, and `px` does not. Never set the root in `px`.
* **Start with the narrow layout**, and add columns with `min-width` queries, or without any:
  `repeat(auto-fit, minmax(min(16rem, 100%), 1fr))`.
* **A component that is used in several places asks its container**, with `@container`, and not the window.
* **Use `dvh`, not `vh`**, for full height on phones, where the address bar comes and goes.
* **Test with the longest real text**, and with a German translation.

Failure-mode check: **at 320 pixels, does the page itself scroll sideways?**
