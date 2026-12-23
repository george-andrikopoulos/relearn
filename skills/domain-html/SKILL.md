---
name: domain-html
description: "Engineering discipline for working in html. Covers: a control is a native element; a layout follows the text direction; a layout holds at 320 pixels; a page follows the readers settings; a page starts with five lines; a page states what it may load; a table holds data and names its headers; an id names one element that exists; an image says what it is for; colour is never the only signal; every field has a label; focus is seen and comes back; focus moves out before a part is hidden; headings and landmarks are the outline; specificity stays flat with layers"
---

# domain: html rules

## What can be clicked is a button, a link or an input, never a div with a handler [R:a-control-is-a-native-element]

> Partly held by lint:relearn/click-on-text + lint:jsx-a11y/no-static-element-interactions + pack-test:page/click-on-text where the controls pack is installed; a page or a state that no test opens, and one handler on a parent for text and controls is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits govuk-frontend 904cbcd03; base-ui 01ba3f56, 63be369c -- read 2026-12-23, for what was added that day; extended from commits next.js 7d4d709587, 1a3f950777; react-router 97c02f1c; react-spectrum 3ee3fd8dd; directus a7c16ca97, read 2026-12-23.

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

## Use start and end, not left and right [R:a-layout-follows-the-text-direction]

> Partly held by lint:property-layout-mappings + lint:relearn/arrow-keys-ask-direction + pack-test:page/stays-on-its-side where the controls pack is installed; an icon that is not mirrored, scrollLeft, and arrow keys that ask for the direction and swap wrongly is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits bootstrap 6258ed42f, a221626eb; base-ui 8db1aa95e; zag 4cdd554b8; ariakit 1bfcecc8; carbon 1821bd5c7 -- read 2026-12-23.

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

## The page works at 320 pixels wide and at 400% zoom, and only wide content scrolls sideways [R:a-layout-holds-at-320-pixels]

> Partly held by pack-test:page/too-wide + lint:relearn/track-can-shrink + lint:relearn/no-fixed-width where the controls pack is installed; a page or a state that no test opens is held by this instruction alone, and without the pack so is the whole rule.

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

## Dark mode, reduced motion and font size come from the reader's settings [R:a-page-follows-the-readers-settings]

> Partly held by lint:relearn/motion-is-asked-for + pack-test:page/still-moving + pack-test:page/one-theme where the controls pack is installed; forced colours, print and larger text, and a page that no test opens is held by this instruction alone, and without the pack so is the whole rule.

```css
:root { color-scheme: light dark; --page: light-dark(#fff, #16181d); --text: light-dark(#1b1e24, #e8eaee); }
body { background: var(--page); color: var(--text); }

@media (prefers-reduced-motion: no-preference) { .panel { transition: transform 200ms; } }
```

* **State `color-scheme`.** It turns the scrollbars, form fields and default colours as well. Without it a
  dark page has white inputs.
* **Always set text and background together.** With only one of them set, somebody's default makes the
  other the same colour.
* **Name colours by their job**, so that a theme is one set of values. A button that overrides the choice
  sets `color-scheme` on the root, and remembers it.
* **Add motion where it is welcome** and do not remove it where it is not. What someone forgets is then
  still.
* **Nothing moves by itself for more than five seconds** without a way to stop it, and nothing flashes more
  than three times a second.
* **Leave the root font size alone.** `html { font-size: 62.5% }` or a size in `px` changes or ignores what
  the reader chose.
* **Support `forced-colors`** by using real borders and native controls. Backgrounds and shadows vanish
  there. Give a shape made of colour a `border: 1px solid transparent`. It is invisible normally, and turned
  black in Edge with forced colours on (material-ui 3f1a6109bc; bootstrap cdfbb05c3 does it with `outline`).
* **Give a report a print style**: black on white, no navigation, and `break-inside: avoid` on tables and
  figures.

Failure-mode check: **with the system on dark, large text and no motion, does the page look intended?**

## Every page states its doctype, language, encoding, viewport and title [R:a-page-starts-with-five-lines]

> Partly held by lint:relearn/page-start + pack-test:page/start where the controls pack is installed; a `lang` or a title that is present and wrong is held by this instruction alone, and without the pack so is the whole rule.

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

## A page names the sources it may load and run, so that injected code does nothing [R:a-page-states-what-it-may-load]

> Partly held by lint:relearn/inline-script + lint:require-sri + pack-test:html/csp.mjs where the controls pack is installed; a page whose header no test reads, and an allowed host that serves what an attacker wants is held by this instruction alone, and without the pack so is the whole rule.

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

## Data goes in a real table with header cells, and a layout never does [R:a-table-holds-data-and-names-its-headers]

> Partly held by lint:relearn/table-headers + pack-test:page/figures-without-a-table where the controls pack is installed; `scope="col"` where `row` was meant, and figures with elements inside the cells is held by this instruction alone, and without the pack so is the whole rule.

```html
<table>
  <caption>Orders by month, 2026</caption>
  <thead><tr><th scope="col">Month</th><th scope="col">Orders</th></tr></thead>
  <tbody><tr><th scope="row">September</th><td>1,900</td></tr></tbody>
</table>
```

* **`<th>` with `scope`** for the headers of columns *and* rows. Each number is then announced with both.
* **A `<caption>` names the table**, and says the unit and the date.
* **Align numbers to the right**, with `font-variant-numeric: tabular-nums`, one number of decimals per
  column, and the unit in the header.
* **Say "none" and "not measured" differently.** An empty cell could be either
  (`[R:no-sentinel-values]`).
* **Let a wide table scroll within its own box**, which can take focus (`tabindex="0"`) and has a name, so
  that a keyboard can scroll it. Do not turn rows into cards with `display: block`: some browsers then no
  longer treat it as a table.
* **Keep the header in view** in a long one: `position: sticky; top: 0`, with a background.
* **A sortable column has a `<button>` in its header**, and `aria-sort` on the `<th>`.
* **Offer the data as a file** if anyone will compute with it.

Failure-mode check, for one cell in the middle: **read alone, does it still say which row and column it
belongs to?**

## An id names one element, and every reference to it finds that element [R:an-id-names-one-element-that-exists]

> Partly held by lint:no-dup-id + lint:no-missing-references + pack-test:page/points-at-nothing where the controls pack is installed; a reference to the wrong element that does exist, and a target inside a shadow root is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits base-ui d6ffbb02e; radix primitives c5cb4274, 63eab8e4, e6d30467; material-ui 0221d1785; govuk-frontend acdaa1f1b; gitea 4ea8f33ae; bootstrap b0cc69c62 -- read 2026-12-23.

A reference by `id` is a pointer. HTML reports neither a second target nor a missing one.

```html
<label for="email">Work</label>    <input id="email">
<label for="email">Private</label> <input id="email">   <!-- a click on "Private" goes to the first -->

<input id="phone" aria-describedby="phone-error">        <!-- no such element: nothing is read out -->
```

* **Make the `id` from something unique**: the record's key, or the framework's own function, such as
  `useId` in React. A component that writes `id="email"` can be used only once in a page.
* **Render the reference and its target together.** When the error text goes away, the `aria-describedby`
  goes too.
* **Set `aria-controls` and `aria-labelledby` only while the target is in the page.** A closed dialog that is
  not rendered has no `id` to point to. Radix and Base UI both had this one.
* **Copying a template copies its `id`s.** Give each copy new ones.
* **An `id` does not cross a shadow root.** Keep the label and the field on one side.
* **Check it with a tool.** `html-validate` has `no-dup-id` and `no-missing-references`. axe has
  `aria-valid-attr-value`, and it sees what a script has rendered.

Failure-mode check: **if this component is in the page twice, whose label is it?**

Names for fields are `[R:every-field-has-a-label]`.

## Every image has an alt text for its purpose, or an empty one, and states its size [R:an-image-says-what-it-is-for]

> Partly held by lint:relearn/image-text + lint:jsx-a11y/alt-text where the controls pack is installed; whether the text tells the reader what the image is for is held by this instruction alone, and without the pack so is the whole rule.

```html
<img src="q3.svg" alt="Orders rose from 1,200 in July to 1,900 in September" width="640" height="360">
<img src="divider.svg" alt="" width="640" height="8">
```

* **Write what it tells the reader.** For a chart that is the finding and not "a bar chart". The numbers
  belong in a table nearby.
* **Decoration has `alt=""`**, which says "skip this". Leaving the attribute out says nothing, and the
  file name may be read instead.
* **An image that is a link or a button is named by what it does**: "Search", not "magnifying glass".
* **Do not repeat the caption.** If the text beside it says everything, the alt text is empty.
* **State `width` and `height`.** The browser keeps the space free, and with `height: auto` in the CSS the
  image still scales.
* **An inline `<svg>` that means something** needs `role="img"` and an `aria-label`. One that does not
  gets `aria-hidden="true"`.
* **No text inside images.** It cannot be searched, translated, enlarged or read aloud.
* **Load what is far down with `loading="lazy"`**, and never the first large image.

Failure-mode check, for each image: **if it did not load, what would the reader miss?**

## Text has enough contrast, and nothing is said by colour alone [R:colour-is-never-the-only-signal]

> Partly held by pack-test:axe/color-contrast + pack-test:page/told-by-colour-alone + pack-test:page/pale-field where the controls pack is installed; a word or a row that only its colour marks, text over an image, and a state that no test opens is held by this instruction alone, and without the pack so is the whole rule.

| What | Least contrast with its background |
|---|---|
| Text | 4.5 : 1 |
| Large text: 24 px, or 18.7 px bold | 3 : 1 |
| Borders of inputs, icons, focus rings, lines in a chart | 3 : 1 |

* **Compute the ratio and do not judge by eye.** The browser's developer tools show it in the colour
  picker, and `axe` or Lighthouse check a whole page.
* **Check every state**: hover, visited, disabled, selected, placeholder, and text over an image.
* **Check both themes.** A colour that works on white often fails on black.
* **Add a second sign**: a word, an icon, a shape, a dash pattern. "Failed" in red, not only red. Links
  within text are underlined.
* **Label the lines of a chart directly** rather than through a legend of colours.
* **Name colours by their job**, `--text-muted` and `--danger`, in one place. The pair of text and
  background is then checked once and not on each page.
* **Look at it in grey.** Print it, or use the developer tools to emulate colour blindness.

Failure-mode check: **on a black-and-white print, which information is gone?**

## Every input has a visible label tied to it, and an error that says what to do [R:every-field-has-a-label]

> Partly held by lint:relearn/field-label + lint:jsx-a11y/control-has-associated-label + pack-test:axe/label where the controls pack is installed; whether the label's words are right, and an error message tied to no field is held by this instruction alone, and without the pack so is the whole rule.

```html
<label for="email">Email</label>
<input id="email" name="email" type="email" autocomplete="email" required
       aria-describedby="email-error">
<p id="email-error">Enter an address such as name@example.com</p>
```

* **Connect them** with `for` and `id`, or put the input inside the label. A click on the text then puts
  the cursor in the field, which is a quick test.
* **A placeholder is an example**, not a label. It disappears when it is needed, and is usually too pale.
* **Give the field its `name`.** Without one it is not submitted, and nothing reports it.
* **Choose the type and `autocomplete`.** They decide the keyboard on a phone, the browser's own check and
  whether a password manager works. Never block pasting.
* **Put the error beside the field, in words that help**, connect it with `aria-describedby`, and set
  `aria-invalid="true"`. A red border says nothing to many people.
* **Keep what was typed** when the form comes back with an error.
* **Group radio buttons** in a `<fieldset>` with a `<legend>`, which asks the question.
* **The browser's check is a courtesy.** Anyone can send the request without it, so the server decides
  (`[R:a-request-is-parsed-before-the-handler]`).

Failure-mode check, for each input: **does a click on its label put the cursor in it?**

## Keyboard focus is always visible, follows the reading order, and returns where it came from [R:focus-is-seen-and-comes-back]

> Partly held by pack-test:page/focus-not-seen + pack-test:dialog/focus-does-not-come-back + lint:declaration-property-value-disallowed-list where the controls pack is installed; where the focus goes after a deletion, and a page or a dialog that no test opens is held by this instruction alone, and without the pack so is the whole rule.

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

## Move the focus out before you hide a part, and undo the hiding once [R:focus-moves-out-before-a-part-is-hidden]

> Partly held by lint:relearn/hidden-by-hand + pack-test:lib/layer.ts + pack-test:dialog/page-is-back-too-early where the controls pack is installed; a way out that never closes the layer, and a dialog of a library that no test opens is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits carbon 3579befd4; focus-trap b6ea4b5; base-ui 9dd3b0d48; angular components a4e2b32cf; floating-ui c9f19ece; react-spectrum c4c32e755; zag 44445ae6b; headlessui 07c9f1f -- read 2026-12-23.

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

## Headings and landmarks describe the page's structure, and are never chosen for their size [R:headings-and-landmarks-are-the-outline]

> Partly held by lint:relearn/outline + lint:heading-level + pack-test:page/looks-like-a-heading where the controls pack is installed; a false heading no larger than the text, and a page that no test opens is held by this instruction alone, and without the pack so is the whole rule.

Sighted readers skim. Screen-reader users do the same with a key that jumps from heading to heading,
and that works only if the headings are real.

* **One `<h1>`, and no level skipped on the way down.** Read the headings alone: they should make a table
  of contents.
* **Set the size in CSS.** A heading that is too large needs a style, not another level.
* **Use the landmarks**: `<header>`, `<nav>`, one `<main>`, `<aside>`, `<footer>`. Name two of a kind with
  `aria-label`.
* **Begin with a link to the content** where a long navigation comes first.
* **A list is a `<ul>` or `<ol>`.** It is announced with its length.
* **Put things in reading order in the source.** `order` and grid placement move what is seen, and
  neither the keyboard nor a screen reader follows.
* **Mind the parser.** It repairs without telling you: a `<div>` inside a `<p>` ends the paragraph, and a
  `<table>` gets a `<tbody>`. A selector or a script then finds another tree than the one written. Run a
  validator in the build.
* **Give each heading an `id`** in a long document, so that a section can be linked.

Failure-mode check: **with every style removed, is the page still in order and easy to skim?**

## Style with single classes in ordered layers, and never win an argument with !important [R:specificity-stays-flat-with-layers]

> Partly held by lint:relearn/in-a-layer + lint:selector-max-id + lint:declaration-no-important where the controls pack is installed; a pseudo-class or an attribute added only for its weight, and styles set by a script is held by this instruction alone, and without the pack so is the whole rule.

```css
@layer reset, base, components, utilities;
@layer base       { a { color: var(--link); } }
@layer components { .card { padding: 1rem; } }
```

With layers, the order in the first line decides, and the selector's weight counts only within a layer.

* **Declare the order once, at the top.** A later layer wins.
* **What is in no layer wins over all of them.** Put a library's CSS in a layer when you import it,
  `@import url("lib.css") layer(vendor);`, and your own code overrides it without effort.
* **`!important` turns the order around**, so the earliest layer wins and unlayered code loses. It is for
  what must never be overridden, such as `[hidden]`, and for nothing else.
* **One class per rule.** No IDs, no `div.card > ul li a`. Such a selector fixes the HTML in place as well.
* **Use `:where(..)`** for defaults: it adds no weight. `:is(..)` and `:not(..)` take that of their
  heaviest argument.
* **Values that repeat are custom properties**: colours, spaces, sizes, layers of `z-index`. A misspelled
  name is no error. The property then behaves as if unset, so let a linter check them.
* **Delete styles with the thing they styled.** Keep both in one place, so that this is possible.

Failure-mode check, for each new rule: **what must the next person write to override this?**

<!-- relearn:generated v0.8.1 sha256=1940feaf30685e888ab30a288cfe4fa0d58b03940ed18525067d03f4e868713a rules=R:a-control-is-a-native-element,R:a-layout-follows-the-text-direction,R:a-layout-holds-at-320-pixels,R:a-page-follows-the-readers-settings,R:a-page-starts-with-five-lines,R:a-page-states-what-it-may-load,R:a-table-holds-data-and-names-its-headers,R:an-id-names-one-element-that-exists,R:an-image-says-what-it-is-for,R:colour-is-never-the-only-signal,R:every-field-has-a-label,R:focus-is-seen-and-comes-back,R:focus-moves-out-before-a-part-is-hidden,R:headings-and-landmarks-are-the-outline,R:specificity-stays-flat-with-layers -- DO NOT EDIT; regenerate with `relearn build` -->
