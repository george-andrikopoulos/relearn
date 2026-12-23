+++
tag = "R:a-layout-follows-the-text-direction"
title = "Use start and end, not left and right"
error_class = "Placing things with `left`, `right` and `margin-left`, or mapping the right arrow key to 'next', so that in Arabic or Hebrew the badge sits on the wrong side and the keys move backwards"
home = { kind = "domain", name = "html" }
created = "2026-12-23"
origin = "codified"
source = "Commits bootstrap 6258ed42f, a221626eb; base-ui 8db1aa95e; zag 4cdd554b8; ariakit 1bfcecc8; carbon 1821bd5c7 -- read 2026-12-23"
status = { kind = "partial", by = "lint:property-layout-mappings + lint:relearn/arrow-keys-ask-direction + pack-test:page/stays-on-its-side", uncovered = "an icon that is not mirrored, scrollLeft, and arrow keys that ask for the direction and swap wrongly", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects had fixed it, four of them in the arrow keys, where no style sheet helps."
+++

With `dir="rtl"` text and flex rows turn round by themselves. `left` and `right` do not.

```css
.badge { position: absolute; inset-inline-end: 0; margin-inline-start: 8px; }
.icon-next:dir(rtl) { scale: -1 1; }
```

```js
const rtl = getComputedStyle(list).direction === "rtl";
const nextKey = rtl ? "ArrowLeft" : "ArrowRight";
```

In a bar 400 pixels wide with `dir="rtl"`, `right: 0` put the badge at 380 and `inset-inline-end: 0` at 0.

* **Write `inline-start` and `inline-end`** for margin, padding, border and inset, and `text-align: start`.
* **Swap the left and right arrow keys in a horizontal list or a grid.** Up and down stay. In a vertical menu
  only the keys that open and close a submenu change sides.
* **Read the direction from the element**, not from `document.dir`. That was empty while the element was
  `rtl` through its parent.
* **Mirror an icon that points along the text**, such as next or back. Leave a clock, a tick and a logo alone.
* **Expect `scrollLeft` below zero.** It is 0 at the right edge and went to -50, and setting 50 did nothing.
* **State `dir` beside `lang` on `<html>`**, and `dir="auto"` on text that a user wrote.
* **Look at the page once with `dir="rtl"`**, and go through it with the arrow keys.

Failure-mode check: **with `dir="rtl"` on the page, is anything still on the side where it was?**

This was measured in Edge 159.
