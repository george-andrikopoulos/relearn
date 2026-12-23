+++
tag = "R:order-by-explicit-rank"
title = "Order by an explicit rank, not an incidental string sort"
error_class = "Deriving a meaningful order from an incidental lexical sort, so the order is an alphabetical accident rather than a stated intent"
home = { kind = "project", path = "relearn" }
created = "2026-08-13"
origin = "mined"
status = { kind = "partial", by = "test:home_rank_orders_general_before_specific + test:pokes_are_ordered_by_rank_then_tag", uncovered = "an order that a new emitter, report or script gives its own output", date = "2026-12-23" }
incident = "relearn (2026-08-13): the copilot and AGENTS.md emitters ordered rules by home slug string, which sorts domain-rust before global ('d' < 'g') -- putting the broadest layer in the middle by accident and leaving two ordering tests asserting opposite orders. Caught in integration review; fixed with an explicit home_rank (global -> domain -> project)."
+++

Sorting by a string field gives an order, and it is the alphabet's. Three layers, meant to run from
general to specific:

```bash
printf '%s\n' global domain-rust project-x | sort
# domain-rust
# global          the broadest layer, now in the middle
# project-x
```

* **Give output with a meaningful order an explicit rank** that states the intent: general to
  specific, most to least severe.
* **Sort by the rank first, and by the string only to break ties.** An alphabetical accident is not an
  ordering decision, and it changes silently the day the strings change.

Failure-mode check: **if one of these names were changed, would the order change with it?**
