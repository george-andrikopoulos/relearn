+++
tag = "R:an-iota-constant-is-not-a-closed-set"
title = "Go has no closed enum: make the zero constant invalid, and let a linter check every switch"
error_class = "Declaring states as `iota` constants and switching on them as if the compiler checked exhaustiveness -- so a constant added later falls into every switch's default or into no case at all, any integer converts to the type, and the first constant (zero) is what every uninitialised field silently holds"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:exhaustive + lint:relearnvet/enumconv + lint:relearnvet/enumzero", uncovered = "a chain of if instead of a switch, and a parse function that lets a wrong number through", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Every other language in this corpus can make a missing case a compile error -- Rust's match, Java's sealed switch, Python's assert_never, TypeScript's never -- and Go cannot; the `iota` block looks like an enum and carries none of an enum's guarantees."
+++

Go has no enum. An `iota` block is a list of integer constants of a defined type; nothing stops
`State(42)`, and a `switch` that omits a constant compiles.

```go
type State int

const (
    StateUnknown State = iota   // zero: what an unset field holds, and invalid
    StatePending
    StateActive
    StateClosed
)
```

* **The zero constant means "unset"**, and is refused by whatever parses a `State`, so a
  forgotten initialisation is detectable rather than silently `Pending`
  (`[R:a-zero-value-is-a-state]`).
* **Exhaustiveness is a linter's job here**: `exhaustive` in golangci-lint reports a `switch`
  on an enum-like type that misses a constant. Turn it on in the gate, with `default` not
  counted as covering — the guarantee `[R:a-discriminated-union-ends-in-never]` gets from the
  TypeScript compiler.
* **Variants carrying different data are a sum type**: an interface with an unexported marker
  method, implemented only by the variant structs in that package, and a type switch over it.
  `gochecksumtype` checks those switches are exhaustive. This is as close as Go gets to
  `[R:seal-the-alternatives]`.
* **Parse at the boundary**: a `State` arriving as text or a number goes through one function
  that refuses unknown values; generate `String()` with `stringer`.
* **No bare `bool` for a named state** where a third value is plausible.

Failure-mode check: **if a constant is added tomorrow, which tool tells me every switch that
does not handle it?**
