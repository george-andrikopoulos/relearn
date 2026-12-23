+++
tag = "R:an-image-says-what-it-is-for"
title = "Every image has an alt text for its purpose, or an empty one, and states its size"
error_class = "Leaving `alt` out, so that a screen reader may read the file name aloud, filling it with \"image of\", or leaving out the size, so that the text jumps when the image arrives"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/image-text + lint:jsx-a11y/alt-text", uncovered = "whether the text tells the reader what the image is for", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. Codified from WCAG 2.2, section 1.1.1, and the HTML standard's section on images."
+++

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
