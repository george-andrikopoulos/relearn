+++
tag = "R:a-page-follows-the-readers-settings"
title = "Dark mode, reduced motion and font size come from the reader's settings"
error_class = "Fixing one theme, one text size and an animation for everybody, or adding dark mode by inverting a few colours, so that form fields stay white, and moving content makes some people ill"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/motion-is-asked-for + pack-test:page/still-moving + pack-test:page/one-theme", uncovered = "forced colours, print and larger text, and a page that no test opens", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. Codified from WCAG 2.2, sections 1.4.4, 2.2.2 and 2.3.3, and CSS Media Queries level 5."
+++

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
