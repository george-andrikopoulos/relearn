+++
tag = "R:measure-cost-per-task"
title = "Measure cost-per-completed-task; never choose by price tier"
error_class = "Choosing a mechanism or model by its reputation or price tier rather than its measured cost to complete the task"
home = { kind = "global" }
created = "2026-07-21"
origin = "mined"
status = { kind = "active" }
incident = "Measured 2026-07-21: on George's workload Fable ran 2-3x the tokens per task versus Opus 4.8, making Opus both cheaper per completed task and higher quality -- so the mechanical rust-* agents carry no cheaper-tier override. A model's price tier (Haiku is the cheap one) is not its cost per completed task; a verbose model that triples tokens or needs a retry is dearer."
published_incident = "A model was chosen by its price tier rather than by what it consumed on the work. Measured against the task actually being run, the cheaper-per-token model used two to three times the tokens to reach the same result, making the more expensive one both cheaper per completed task and better — so the assignment that looked like a saving was a loss in both directions. A verbose model that triples token use, or fails and needs a retry, is dearer than a flagship that lands it once."
+++

Choose a mechanism or model by what it costs to complete the task. Its reputation and its sticker
price are not that cost.

```text
Cheaper per token:  2 to 3 times the tokens per task
Dearer per token:   fewer tokens and a better result: cheaper per completed task
```

* **Measure the cost to complete the task**: tokens consumed times price, retries included.
  Choose on that measured cost, never on reputation or price tier.
* **After choosing, find the configuration that defeats the choice, and bound it.** Ask the check
  below of the mechanism you picked.

Failure-mode check: **under what configuration does this cause the exact harm it was chosen to
prevent?**
