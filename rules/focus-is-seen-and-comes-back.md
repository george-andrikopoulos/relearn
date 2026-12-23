+++
tag = "R:focus-is-seen-and-comes-back"
title = "Keyboard focus is always visible, follows the reading order, and returns where it came from"
error_class = "Removing the outline because it is ugly, setting positive `tabindex` values, or building an overlay by hand, so that a keyboard user cannot see where they are, or tabs through the page behind a dialog"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-test:page/focus-not-seen + pack-test:dialog/focus-does-not-come-back + lint:declaration-property-value-disallowed-list", uncovered = "where the focus goes after a deletion, and a page or a dialog that no test opens", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. In Edge 159 a `<dialog>` opened with `showModal()` took the focus, kept it from the page behind, and gave it back to the button on closing."
+++

```css
:focus-visible { outline: 3px solid var(--focus); outline-offset: 2px; }
```

* **Never write `outline: none` without a replacement** as visible as the original. `:focus-visible` shows
  it to keyboard users and not on each click.
* **Only `tabindex="0"` and `"-1"`.** A positive number jumps ahead of everything else on the page. The
  order comes from the source.
* **Use `<dialog>` with `showModal()`.** It handles focus, Escape, and the page behind, which can then
  not be reached. A `<div>` with a high `z-index` does none of that.
* **When content changes, move the focus or announce it.** After a page change in a single-page app, focus
  the new heading. After something is deleted, focus its neighbour, since focus otherwise falls back to
  the beginning. For a message use `role="status"`, which has to be in the page before its text.
* **Announce the failure too.** A progress bar in carbon went on saying "Loading" after an error (96e76ffe4).
  Put every end state through the same `role="status"` element, also "no results" (material-ui e50ce16b06).
* **Do not hide the focused element** under a fixed header: `scroll-padding-top`.
* **Hide things completely**: `hidden`, `display: none` or `inert`, and move the focus out first
  (`[R:focus-moves-out-before-a-part-is-hidden]`). With `opacity: 0` they can still be
  reached with Tab.
* **Make targets at least 24 by 24 pixels**, better 44 on a touch screen.

Failure-mode check: **press Tab from top to bottom. Is it clear at every moment where you are?**
