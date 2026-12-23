+++
tag = "R:headings-and-landmarks-are-the-outline"
title = "Headings and landmarks describe the page's structure, and are never chosen for their size"
error_class = "Using bold text for a heading, or picking `<h4>` because it looks right, and building everything from `<div>`, so that someone who moves by heading or by region finds no way through the page"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/outline + lint:heading-level + pack-test:page/looks-like-a-heading", uncovered = "a false heading no larger than the text, and a page that no test opens", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. Codified from WCAG 2.2, sections 1.3.1 and 2.4.6; an HTML parser also closed a `<p>` as soon as a `<div>` was put in it."
+++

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
