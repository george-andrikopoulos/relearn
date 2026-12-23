+++
tag = "R:a-slice-shares-its-backing-array"
title = "A slice is a view onto a shared array: `append` may or may not copy, so clone when ownership changes"
error_class = "Treating a slice as an independent value -- appending to a subslice and overwriting the parent's elements, returning a slice of an internal buffer that the caller then mutates, keeping a small subslice of a large array and retaining all of it, or modifying the copy a `range` loop hands out and expecting the slice to change -- so two parts of a program write the same memory and the outcome depends on whether `append` had spare capacity"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "type:held.List + lint:relearnvet/appendshared + pack-property:heldtest.KeepsArgument", uncovered = "an append to a parameter without a test, and a slice stored or returned without a copy", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. `append` reallocates only when capacity runs out, so the same line aliases the original array on one run and copies it on another; the bug depends on a capacity nobody printed, and passes every test whose slices happened to be full."
+++

A slice is a pointer, a length and a capacity over an underlying array. Slicing shares the
array; `append` writes into it if there is spare capacity and allocates a new one only if there
is not.

```go
a := make([]int, 3, 10)
b := a[:2]
b = append(b, 99)   // capacity remains: writes a[2]; a changes too
```

* **Clone when a slice changes hands.** A function storing a slice it was given, or returning
  one of its internal buffers, copies it: `slices.Clone(s)` (1.21+). Otherwise caller and
  callee share every later write.
* **Clone the inner slices and maps as well.** `slices.Clone` and `maps.Clone` copy one level.
  After `b := slices.Clone(a)`, the write `b[0].Options[0] = "rw"` still changes `a`. containerd
  used the clone and kept the bug (b73b82f2a). A test that takes its "before" copy the same way
  cannot see it.
* **Never `append` to a slice that others hold**, even to build a temporary value. Two calls of
  `append(stored, x...)` can write the same spare capacity, and the first result then changes. Use
  `slices.Concat(stored, x)`. Caddy built a password cache key this way, across concurrent requests
  (f89626aa).
* **Cap a subslice you will append to**: the full slice expression `s[lo:hi:hi]` sets capacity
  equal to length, so the next `append` must allocate.
* **A small subslice keeps the whole array alive.** Copy the bytes you keep out of a large
  read buffer, or the buffer cannot be collected.
* **`range` hands out copies.** `for _, v := range items { v.Count++ }` changes the copy; write
  `items[i].Count++`, or hold pointers deliberately.
* **Maps are shared the same way.** Assigning a map copies the reference — `[R:a-copy-is-one-level-deep]`, as in Python, and
  `[R:a-view-is-not-a-copy]`, as in Java.

Failure-mode check, for every slice that crosses a function boundary or is appended to: **who
else holds this backing array, and would they see this write?**
