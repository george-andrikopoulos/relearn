+++
tag = "R:an-id-names-one-element-that-exists"
title = "An id names one element, and every reference to it finds that element"
error_class = "Repeating an id, or pointing for, aria-describedby or aria-controls at an element that is not in the page, so that a label or a message belongs to the wrong field or to none"
home = { kind = "domain", name = "html" }
created = "2026-12-23"
origin = "codified"
source = "Commits base-ui d6ffbb02e; radix primitives c5cb4274, 63eab8e4, e6d30467; material-ui 0221d1785; govuk-frontend acdaa1f1b; gitea 4ea8f33ae; bootstrap b0cc69c62 -- read 2026-12-23"
status = { kind = "partial", by = "lint:no-dup-id + lint:no-missing-references + pack-test:page/points-at-nothing", uncovered = "a reference to the wrong element that does exist, and a target inside a shadow root", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Six projects had fixed it. It was run in Edge 159, and html-validate 11.30.0 and axe-core 4.14.1 were run on a wrong and a right page."
+++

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
