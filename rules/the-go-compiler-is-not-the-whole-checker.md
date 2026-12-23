+++
tag = "R:the-go-compiler-is-not-the-whole-checker"
title = "vet, staticcheck, errcheck and the race detector run in the gate: `go build` passing proves little"
error_class = "Treating a clean `go build` as a checked program, when the compiler accepts an ignored error, a copied mutex, a printf verb that does not match its argument, an unreachable loop exit and every data race -- so the defects Go's own tooling exists to find ship because nothing in the gate ran that tooling, and a race that appears once in ten thousand runs is found in production instead of by `-race`"
home = { kind = "domain", name = "go" }
created = "2026-12-12"
origin = "codified"
source = "Commits tools 749de1fc7 -- read 2026-12-23, for what was added that day"
status = { kind = "partial", by = "lint:errcheck + pack-test:go-test-race", uncovered = "whether the push and the CI job run gate.sh", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 when `domain-go` was created, the same day as the Python, PyO3 and TypeScript homes. `go` had been in `emit::domain_globs` from the start, so a home would attach on reading any `.go` file, and the corpus held nothing for it. This rule leads because most of the set names an analyzer as its control, and an analyzer that is not in the gate is advice to whoever remembers to run it."
+++

Go's compiler is deliberately small. It refuses an import or a local that nothing uses, and
very little else; the checks that catch real defects live in separate tools, and none runs unless the gate
runs it.

* **`go vet ./...`** — printf verbs against their arguments, copied locks (`copylocks`), a
  `context.CancelFunc` never called (`lostcancel`), unreachable code, struct tags that do not
  parse, `wg.Add` inside the new goroutine (`waitgroup`). `nilness` and `shadow` are not part of it: enable
  them under `govet` in golangci-lint. From Go 1.28 it also reports a `bufio.Scanner` or `sql.Rows` loop
  whose `Err` nobody reads (`[R:a-loop-that-ends-is-asked-why]`).
* **`staticcheck`** and **`errcheck`** — through `golangci-lint`, whose defaults include both.
  Commit the configuration (`.golangci.yml`) so every machine and CI run the same set, and add
  the analyzers this set names: `exhaustive`, `gochecksumtype`, `bodyclose`, `noctx`,
  `contextcheck`, `gosec`.
* **`go test -race ./...`** — the race detector instruments memory accesses and reports a race
  the run actually executed. It finds nothing on a path the tests do not run, so it belongs on
  the tests that exercise concurrency, in the gate, every time.
* **`govulncheck ./...`** — reports a known vulnerability only when the code calls the affected
  function, which keeps its findings worth reading.

Pin the tools' versions (a `tool` directive in `go.mod`, Go 1.24+), or a new linter release
changes the verdict of an unchanged commit.

This is `[R:guarantee-needs-a-reader]` for a toolchain that ships its readers separately;
`[R:a-bundler-strips-types-it-never-checks]` is the TypeScript form.

Failure-mode check: **if I ignore an error or race on a map now, which command in the gate
fails?**
