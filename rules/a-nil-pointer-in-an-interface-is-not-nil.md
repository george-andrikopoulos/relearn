+++
tag = "R:a-nil-pointer-in-an-interface-is-not-nil"
title = "An interface holding a nil pointer is not nil: return a literal nil, never a typed one"
error_class = "Returning a nil pointer of a concrete type through an interface result -- `var e *MyError; return e` as an `error`, or a nil `*T` as an `io.Reader` -- so the interface value carries a type and compares unequal to nil, `if err != nil` takes the failure branch on success, and a method call on it dereferences nil far from where the nil was created"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:relearnvet/typednil + lint:staticcheck/SA4023", uncovered = "a nil pointer that comes from a parameter, a field, a map or a call with two results", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. An interface value is a pair of a type and a pointer, and is nil only when both are; the code that creates the non-nil nil reads as correct, compiles, and fails only at a caller that trusted `!= nil`."
+++

An interface value is a (type, value) pair. It equals `nil` only when both halves are empty. A
nil `*MyError` stored in an `error` has a type, so the interface is not nil:

```go
func check() error {
    var e *MyError       // nil pointer
    if bad { e = &MyError{...} }
    return e             // never nil as an error: the caller always sees a failure
}

func check() error {
    if bad { return &MyError{...} }
    return nil           // a literal nil interface
}
```

* **Return `nil` literally** from a function whose result is an interface, on every success
  path. Never route a concrete-typed variable that might be nil into an interface result.
* **Declare error results as `error`**, not as a concrete error type, in any function a caller
  will test against `nil`.
* **The same holds for every interface**: a nil `*bytes.Buffer` passed as an `io.Writer` is a
  non-nil writer that panics on first use.
* **A nil check on an interface does not check what it holds.** Where nil pointers can arrive,
  the method must handle a nil receiver or the constructor must refuse them.

staticcheck's `SA4023` reports a comparison that can have only one answer for this reason, also through a
function that never returns a real nil. `nilness` reports it within one function. It is not in `go vet`:
enable it under `govet` in golangci-lint.

Failure-mode check, for every function returning an interface: **on the success path, is the
value returned the literal `nil`?**
