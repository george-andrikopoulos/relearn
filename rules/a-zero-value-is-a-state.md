+++
tag = "R:a-zero-value-is-a-state"
title = "Every type's zero value is either valid or unreachable: a domain value is a defined type built by its constructor"
error_class = "Exporting a struct whose zero value is invalid -- an empty ID, a nil map that panics on write, an unset required field -- so any caller can write `T{}` and pass it on; using a zero value as a sentinel for 'absent'; or passing domain values as bare `string` and `int` -- so an empty string means both 'unset' and 'empty', an OrderID goes where a UserID belongs, and invalid values travel past the point where they should have been refused"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
source = "Commits hugo 6f42cfbc; minio 0ba8c0a1; VictoriaMetrics de9481208; nats-server c9098475 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:private-field-and-Parse + lint:relearnvet/noliteral", uncovered = "a zero value from var x T or from a field that nobody set", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. Go gives every type a zero value and lets any package construct an exported struct literal, so a constructor is a convention rather than a gate unless the type is designed to make it one; the zero value is the state every new type is in before anyone thinks about it."
+++

In Go every variable starts at its type's zero value, and any package can write `T{}` for an
exported struct. So each type either makes its zero value useful — `sync.Mutex`,
`bytes.Buffer` — or makes invalid values impossible to obtain.

```go
type UserID struct{ v string }                 // unexported field: no literal from outside

func ParseUserID(s string) (UserID, error) {
    if !validID(s) { return UserID{}, fmt.Errorf("user id %q: %w", s, ErrMalformed) }
    return UserID{v: s}, nil
}
func (u UserID) String() string { return u.v }
```

* **Domain values are defined types.** Go's defined types are distinct — `type UserID string`
  and `type OrderID string` do not mix without a conversion, which TypeScript cannot offer
  (`[R:brand-a-domain-identifier]`) — so `[R:newtype-liberally]` costs nothing here.
* **A defined type over a basic type still accepts untyped constants and conversions**:
  `UserID("")` compiles anywhere. Where a value has invariants, wrap it in a struct with an
  unexported field, so the constructor is the only way in (`[R:parse-dont-validate]`,
  `[R:private-fields-only]`).
* **The zero value is never a sentinel** for "absent" (`[R:no-sentinel-values]`). Absence is a
  pointer, a second `ok` result, or a type of its own; `time.Time{}` is a real instant in year 1,
  not "no time".
* **Make the zero value safe where you can**: methods that work on a nil map field by
  allocating lazily, or document that only the constructor's result is valid.
* **A nil map can be read and not written.** `m[k] = v` panics with "assignment to entry in nil map". So a map
  field is made in the constructor, and a decoded or optional map is checked before the first write. hugo,
  minio, VictoriaMetrics and NATS each shipped this. In NATS the map was nil because an earlier error had been
  dropped.
* **Test a time for "not set" with `IsZero`**, and compare two times with `Equal`
  (`[R:a-time-is-compared-with-equal]`).

Failure-mode check, for every exported type: **what does `T{}` mean, and can a caller pass one
where a valid value is required?**
