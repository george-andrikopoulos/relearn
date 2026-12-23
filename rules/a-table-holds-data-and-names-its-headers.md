+++
tag = "R:a-table-holds-data-and-names-its-headers"
title = "Data goes in a real table with header cells, and a layout never does"
error_class = "Building a grid of figures from `<div>`s, or a table with bold cells for headers, so that a number is read aloud with no hint of its row or column, or using a table to place things on the page"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/table-headers + pack-test:page/figures-without-a-table", uncovered = "`scope=\"col\"` where `row` was meant, and figures with elements inside the cells", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. Codified from WCAG 2.2, section 1.3.1, and the HTML standard's section on tables."
+++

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
