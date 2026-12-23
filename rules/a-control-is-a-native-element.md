+++
tag = "R:a-control-is-a-native-element"
title = "What can be clicked is a button, a link or an input, never a div with a handler"
error_class = "Putting a click handler on a `<div>` or `<span>`, or adding `role=\"button\"` to one, so that it cannot be reached or pressed with a keyboard and is not announced, or leaving out a button's type, so that it submits the form"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
source = "Commits govuk-frontend 904cbcd03; base-ui 01ba3f56, 63be369c -- read 2026-12-23, for what was added that day; extended from commits next.js 7d4d709587, 1a3f950777; react-router 97c02f1c; react-spectrum 3ee3fd8dd; directus a7c16ca97, read 2026-12-23"
status = { kind = "partial", by = "lint:relearn/click-on-text + lint:jsx-a11y/no-static-element-interactions + pack-test:page/click-on-text", uncovered = "a page or a state that no test opens, and one handler on a parent for text and controls", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. In Edge 159 a `<div>` with a click handler could not take focus, one with `role=\"button\"` and `tabindex` did not react to Enter, and a `<button>` with no type submitted its form."
+++

```html
<button type="button" class="quiet">Cancel</button>   <!-- does something here -->
<a href="/orders/1823">Order 1823</a>                  <!-- goes somewhere -->
```

A native element brings focus, Enter and Space, a name for screen readers, the disabled state and its
look in high-contrast mode. `role="button"` brings only the announcement, which is then untrue.

* **A button acts and a link goes.** If it can be opened in a new tab, it is an `<a href>`. A link with no
  `href`, or with `href="#"`, is a button in disguise.
* **A script that handles a link leaves the other clicks alone.** Return early if `ctrlKey`, `metaKey`,
  `shiftKey` or `altKey` is set, if `button` is not 0, or if the link has a `target`. Otherwise Ctrl+click
  opens no new tab. Next.js, React Router, React Spectrum and Directus each had to add a part of this.
* **Write the type on every button.** Inside a form the default is `submit`, so "Cancel" saves.
* **Use what the browser has**: `<details>` to unfold, `<dialog>` for a dialog, `<select>`, and
  `<input type="date">`. Each is hard to rebuild completely.
* **Restyle the native element** rather than replace it: `appearance: none`, or `accent-color`.
* **An icon alone needs a name**: `aria-label="Delete order 1823"`. "Delete" twenty times is no help.
* **The first rule of ARIA is not to use it** where an element does the job. Wrong ARIA is worse than
  none.
* **Set an ARIA attribute only where the role allows it.** `aria-expanded` on a radio button and
  `aria-orientation` on a `group` are ignored or misread. axe reports them. GOV.UK and Base UI had to
  take such attributes out again.
* **Never put one control in another**, such as a button inside a link.

Failure-mode check: **unplug the mouse. Can everything still be reached, seen and pressed?**
