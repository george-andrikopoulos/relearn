+++
tag = "R:a-loop-that-ends-is-asked-why"
title = "After a Scan or Next loop, ask for its error"
error_class = "Ending a bufio.Scanner or sql.Rows loop without calling Err, or calling it inside the loop, so that a long line, a broken read or a lost connection looks like the end of the data and half a result is used as the whole"
home = { kind = "domain", name = "go" }
created = "2026-12-23"
origin = "codified"
source = "Commits minikube 5dd0f26cd; cockroach 3941342566; istio 650bdccf; containerd 6e638ad27; moby 745ed9686b; gitea 0e183d81f, c453d09c3; cilium e5400d7b42; pgx 5048785; tools 85bb37444, 749de1fc7 -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearnvet/looperr + type:held.EachLine + type:held.Query", uncovered = "what happens to work already done on the items before the break", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Seven projects had fixed it. In gitea a scanner that stopped early let a push go past a check. Go adds two analyzers for this mistake to go vet in 1.28."
+++

`Scan` and `Next` return `false` for two reasons: the data ended, or something broke. Only `Err` knows
which.

```go
s := bufio.NewScanner(r)
s.Buffer(nil, 1<<20)                       // the longest line you accept: the default is 64 KB
for s.Scan() {
    use(s.Text())
}
if err := s.Err(); err != nil {            // after the loop, not in it
    return fmt.Errorf("read rules: %w", err)
}
```

On Go 1.27.5, three lines with 70,000 bytes in the second gave a loop of one turn and no message. `Err` said
`bufio.Scanner: token too long`.

* **Call `Err` after the loop.** Inside it, `Err` is nil for each whole line. moby and containerd had
  it there.
* **After a broken read, `Scan` first gives you the line that was cut off**, and only then false. A list that
  broke in `allow admin` gave the loop `allow admi`. Where half a line does
  harm, collect, check `Err`, then act.
* **Set the line limit yourself**, or read with `bufio.Reader`, when a stranger or a tool writes the lines.
* **Do the same for `sql.Rows`**: `rows.Err()` after `rows.Next()`. A connection that drops half way ends the
  loop early.
* **When the loop checks something, treat an error as a refusal.** The part you did not read is not approved.
* **Let a tool find it.** `rowserrcheck` in golangci-lint covers `sql.Rows`. For the scanner, run the
  `scannererr` analyzer from `golang.org/x/tools`. It is satisfied by an `Err` anywhere, also one inside the
  loop, which a broken read never reaches. Go 1.28 puts it and `sqlrowserr` in `go vet`. Go 1.27 does
  not have them.

Failure-mode check, for each loop over input: **if the source breaks in the middle, which line finds out?**

A reader cut off by `io.LimitReader` ends with no error at all: `[R:decoded-json-is-not-validated]`.
