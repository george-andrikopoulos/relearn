+++
tag = "R:a-loop-exit-names-what-it-leaves"
title = "Leave a loop with return or a label: break inside select or switch leaves only the select or switch"
error_class = "Writing break where only the inner select or switch ends, or return or break where only one item should be skipped, so that a loop goes on after its stop signal or ends at the first unusual item"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits kubernetes 73169fc4c, b04cc4c2f; podman 5f997a70; navidrome ce0db83; dgraph 857e30f; reth c2e84609 -- read 2026-12-23"
status = { kind = "partial", by = "lint:staticcheck/SA4011", uncovered = "a return or a break that drops the later items, and a break in the middle of a case", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Four Go projects had a loop that did not end, or ended too soon, and reth had the second kind in Rust. In kubernetes a pod whose first probe already existed got none of its other probes."
+++

```go
for {
	select {
	case <-ctx.Done():
		break              // leaves the select; the loop turns again, and at once
	case v := <-in:
		handle(v)
	}
}
```

`ctx.Done()` stays ready for ever, so this loop also uses a whole core.

* **Write `return` when the function has nothing more to do.** It is the clearest exit.
* **Use a label when it has**: `loop: for { ... break loop }`.
* **Treat a change from `if` to `switch` as a change of meaning.** A `break` that ended the loop now ends the
  `switch`. podman had this for three years.
* **`continue` skips one item, `return` and `break` drop the rest.** "This one already exists" is a reason to
  skip it. For each early `return` in a loop over items, say why the later items do not matter.
* **A loop on a ticker never uses `break` for "nothing to do now".** dgraph's rebalancer ran once and then
  never again.
* **Run `staticcheck`.** SA4011 reports a `break` in `select` or `switch` that does nothing, when it is the last
  statement of its case or of an `if` that ends the case. With a line after that `if` it says nothing. `go vet`
  reports neither.
  No tool reports a wrong `return`.
* **Test with the unusual item first in the list**, and with a cancelled context.

Failure-mode check, for each `break`, `continue` and `return` in a loop: **which statement comes next, and
which items does it never reach?**

A closed channel in the same loop is `[R:only-the-sender-closes-a-channel]`. Rust's `break` leaves the loop
from inside a `match`, so only the second half applies there.
