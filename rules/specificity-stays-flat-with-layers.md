+++
tag = "R:specificity-stays-flat-with-layers"
title = "Style with single classes in ordered layers, and never win an argument with !important"
error_class = "Overriding a style with a longer selector, an ID or `!important`, each of which has to be beaten by the next, until no rule can be changed without searching for what it was meant to defeat"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/in-a-layer + lint:selector-max-id + lint:declaration-no-important", uncovered = "a pseudo-class or an attribute added only for its weight, and styles set by a script", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. In Edge 159 a plain class outside any layer beat an ID with a class inside one, and an `!important` inside a layer beat an unlayered `!important`."
+++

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
