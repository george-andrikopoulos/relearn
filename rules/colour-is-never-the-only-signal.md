+++
tag = "R:colour-is-never-the-only-signal"
title = "Text has enough contrast, and nothing is said by colour alone"
error_class = "Choosing pale grey text because it looks calm, or marking an error, a state or a series in a chart only by red and green, so that it is lost in sunlight, in print, and to about one man in twelve"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "pack-test:axe/color-contrast + pack-test:page/told-by-colour-alone + pack-test:page/pale-field", uncovered = "a word or a row that only its colour marks, text over an image, and a state that no test opens", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. Codified from WCAG 2.2, sections 1.4.1, 1.4.3 and 1.4.11."
+++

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
