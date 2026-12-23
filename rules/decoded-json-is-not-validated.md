+++
tag = "R:decoded-json-is-not-validated"
title = "A struct `encoding/json` filled in is not a validated value: missing fields are zero, and unknown ones are ignored"
error_class = "Treating a successful `json.Unmarshal` into a struct as proof the input was well formed, when absent fields silently become zero values indistinguishable from real zeros, unknown and misspelt fields are dropped, keys match struct fields case-insensitively, and numbers decoded into `any` become float64 -- so a request missing a required field proceeds with an empty value, a typo in a config key is ignored, and a large integer ID loses digits"
home = { kind = "domain", name = "go-service" }
created = "2026-12-12"
origin = "codified"
source = "Commits gvisor ed38782b2; VictoriaMetrics baa1c24b3; gitea a25081f38 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "type:held.Decode + lint:forbidigo", uncovered = "whether Check names every range and every relation between fields", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Go set. `json.Unmarshal` returning nil reads as 'the input matched the type', and it means only that nothing was syntactically wrong; the decoder's defaults are permissive by design, and every one of them turns a malformed input into a valid-looking zero."
+++

`encoding/json` fills in whatever it recognises and leaves everything else alone. A nil error
means the JSON parsed; it does not mean the value is complete or correct.

```go
dec := json.NewDecoder(io.LimitReader(r.Body, 1<<20))
dec.DisallowUnknownFields()          // a misspelt key is an error, not silence
var in createUserRequest
if err := dec.Decode(&in); err != nil { return badRequest(err) }
req, err := in.parse()               // required fields, ranges, domain types
```

* **Absent is zero.** A missing `"age"` leaves `Age == 0`, indistinguishable from a real zero.
  Where absence matters, decode into a pointer or a wrapper type and check it, then convert to
  the domain type (`[R:parse-dont-validate]`).
* **Unknown fields are ignored** unless `DisallowUnknownFields` is set — a typo in a config key
  is silently the default.
* **Keys match case-insensitively**: `{"ADMIN": true}` fills a field tagged `admin`, which
  matters when one component decodes and another inspects the raw bytes.
* **Numbers into `any` become `float64`**, which loses integers above 2^53
  (`[R:a-number-is-not-an-integer]`); use `dec.UseNumber()`, or decode into typed fields.
  Money never passes through a float (`[R:money-is-not-a-float]`).
* **`omitempty` leaves out a real zero.** `0`, `false` and `""` vanish from the output, and the reader cannot
  tell them from "not set". Use it only where zero means nothing, or on a pointer. `json:"omitempty"`
  without the comma gives the field the name `omitempty`, and `go vet` does not object.
* **`Decode` reads one value and stops.** `{"a":1}{"a":2}` is no error. Call `dec.Token()` after it and expect
  `io.EOF`. Of two equal keys the last one wins, also with no error.
* **Bound the input** with `io.LimitReader` or `http.MaxBytesReader`.
* **Wire structs and domain types are separate**: the struct mirrors the JSON; a `parse` method
  turns it into types that cannot hold the invalid states
  (`[R:a-response-is-unknown-until-parsed]` is the TypeScript form).

Failure-mode check, for every decoded input: **what does this code do with a request that omits
a required field, or spells it wrong?**
