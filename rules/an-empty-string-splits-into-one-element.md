+++
tag = "R:an-empty-string-splits-into-one-element"
title = "Test for an empty string before you split it, because Split returns one empty element"
error_class = "Splitting an optional setting or argument with strings.Split and treating the result as empty when the text is empty, so that the program handles one item whose name is empty"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits syncthing 479712cd; delve af54701; moby 47917135da -- read 2026-12-23"
status = { kind = "partial", by = "type:held.Items + lint:relearnvet/splitempty", uncovered = "a split whose items are kept in a variable or passed on, and what an empty item means", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three Go projects had fixed it. syncthing started a listener for peers that nobody had set, because the empty list had one empty entry."
+++

```go
strings.Split("", ",")      // [""], length 1
strings.Split("a,", ",")    // ["a" ""], length 2
strings.Fields("")          // [], length 0

func list(s string) []string {
	return strings.FieldsFunc(s, func(r rune) bool { return r == ',' })   // no empty items
}
```

Run on Go 1.27. `strings.SplitSeq("", ",")` also gives one turn.

* **Use `strings.Fields` or `FieldsFunc`** where an empty item has no meaning.
* **Where it has one, test `s == ""` first**, and return no items.
* **Decide what `a,,b` and a comma at the end mean.** Refuse them with an error or skip them. Do not hand an
  empty name on.
* **Parse the list once, where the setting is read**, into a slice of checked values. Then `len(peers) == 0`
  is true when there are none.
* **Remember the way back.** `strings.Join(nil, " ")` is `""`, and splitting that gives one item. moby sent a
  list of capabilities to a second process in this way.
* **Test with the setting absent, empty, and with a separator at the end.**

Failure-mode check: **how many items does this give when the setting is empty?**

Rust's `"".split(',')` gives one empty item too, and `split_whitespace` gives none.
