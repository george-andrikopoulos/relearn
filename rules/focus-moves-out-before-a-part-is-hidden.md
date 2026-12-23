+++
tag = "R:focus-moves-out-before-a-part-is-hidden"
title = "Move the focus out before you hide a part, and undo the hiding once"
error_class = "Setting `aria-hidden` or `inert` on a part of the page that holds the focus, or taking the mark off when an inner layer closes while an outer one is open, so that the user types into something a screen reader cannot see, or the page stays dead after the dialog has gone"
home = { kind = "domain", name = "html" }
created = "2026-12-23"
origin = "codified"
source = "Commits carbon 3579befd4; focus-trap b6ea4b5; base-ui 9dd3b0d48; angular components a4e2b32cf; floating-ui c9f19ece; react-spectrum c4c32e755; zag 44445ae6b; headlessui 07c9f1f -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearn/hidden-by-hand + pack-test:lib/layer.ts + pack-test:dialog/page-is-back-too-early", uncovered = "a way out that never closes the layer, and a dialog of a library that no test opens", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed the order, and four had fixed a mark that was left behind or put on the wrong layer."
+++

A dialog makes the page behind it unreachable. The order of the steps decides where the user is afterwards.

```js
function open() {
  opener = document.activeElement;
  dialog.hidden = false;
  dialog.querySelector("button").focus();   // 1. the focus goes in
  page.inert = true;                        // 2. then the page goes away
}
function close() {
  page.inert = false;                       // 1. first the page comes back
  opener.focus();                           // 2. then the focus can go there
  dialog.hidden = true;
}
```

In Edge 159 `inert` around the focused button threw the focus to `<body>`. `focus()` on a button in an inert
part did nothing at all. With `aria-hidden` the focus stayed, and the browser wrote `Blocked aria-hidden on an
element because its descendant retained focus`.

* **Use `<dialog>` and `showModal()` first.** It does this itself (`[R:focus-is-seen-and-comes-back]`).
* **Prefer `inert` to `aria-hidden`** for the page behind. `aria-hidden` leaves the Tab key working there.
* **Count the layers.** With one flag for two dialogs, closing the inner one gave the page back while the outer
  one was open. Keep a counter or a stack.
* **Undo in one place, on every way out**: closed, removed from the page, an error, a change of page.
* **Restore what was there.** A part that was `inert` before you came stays so.
* **Leave messages reachable.** Do not make a `role="status"` element inert with the rest.

Failure-mode check: **at the moment this part is hidden, where is the focus, and who takes the mark off?**
