---
name: domain-go
description: "Engineering discipline for working in go. Covers: a context is passed and honoured; a duration keeps its unit; a failed step releases what came before; a loop exit names what it leaves; a loop that ends is asked why; a nil pointer in an interface is not nil; a panic stays inside its package; a pooled buffer is not yours after put; a slice shares its backing array; a time is compared with equal; a trim takes a set of characters; a zero value is a state; an empty string splits into one element; an integer conversion wraps silently; an iota constant is not a closed set; defer runs when the function returns; every error is checked and wrapped; every goroutine has a way to stop; filepath is for this machine only; only the sender closes a channel; shared state is locked or owned; the go compiler is not the whole checker; the go directive decides loop semantics"
---

# domain: go rules

## A context is the first parameter of every call that can block, is never stored, and is honoured [R:a-context-is-passed-and-honoured]

> Partly held by lint:contextcheck + lint:relearnvet/ctxblock + pack-test:heldtest.Stops where the controls pack is installed; whether a socket read, a long computation or work shared by several callers ends with the right context is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits argo-cd 773bd3ecb; tailscale f29f127a; thanos 9b5f1fe5; containerd 0bc9f7b54, b550526cc; minio b1c849be -- read 2026-12-23, for what was added that day.

A `context.Context` carries a deadline and a cancellation signal down a call chain. It works
only if every function on the way passes it on and every blocking call watches it.

```go
func (s *Store) Load(ctx context.Context, id UserID) (User, error) {
    ctx, cancel := context.WithTimeout(ctx, 2*time.Second)
    defer cancel()
    row := s.db.QueryRowContext(ctx, q, id)   // the Context variant, not QueryRow
    ...
}
```

* **First parameter, named `ctx`**, on every function that does I/O, waits, or calls something
  that does. Use the `...Context` variants: `QueryContext`, `http.NewRequestWithContext`,
  `exec.CommandContext`.
* **Never mint a root below `main`.** `context.Background()` belongs in `main`, tests and
  top-level jobs; `context.TODO()` marks a gap to close. Work that must outlive its request uses
  `context.WithoutCancel(ctx)` (1.21+), which keeps the values and drops the cancellation.
* **Clean up with a context of its own, and give it a deadline.** After a cancellation, a cleanup
  call that takes the same `ctx` fails at once and releases nothing. `WithoutCancel` drops the
  deadline too, so use both:
  `context.WithTimeout(context.WithoutCancel(ctx), cleanupLimit)`. containerd's garbage collector
  had the first half only. One call that never returned held its lock for four and a half hours
  (a9d5caf7f).
* **Work that others will use does not take one caller's context.** That is a shared fetch, a cache fill, an
  unlock, or a connection that lives on after the handler. When the first caller leaves, all the others
  get `context canceled`. Argo CD cancelled a git fetch that several requests waited for, and minio could not
  release a lock. Give such work `WithoutCancel` and a limit of its own.
* **Never store a context in a struct** — the `context` package documentation says so — because
  a stored context outlives the call it described.
* **Always call the cancel function**, usually by `defer cancel()`; `go vet`'s `lostcancel`
  reports a dropped one, which otherwise leaks the timer until the parent ends.
* **Honour it in your own loops**: `select { case <-ctx.Done(): return ctx.Err(); case ... }`,
  and check `ctx.Err()` between steps of long CPU-bound work.
* **Values are for request-scoped data** — a trace ID — never for optional parameters, which
  belong in the signature.

`contextcheck` and `noctx` in golangci-lint report a chain broken by a fresh context and an HTTP
request built without one.

Failure-mode check: **if the caller cancels now, which line in this call chain notices, and how
soon?**

## Keep a length of time in time.Duration, and put the unit in the name of every bare number [R:a-duration-keeps-its-unit]

> Partly held by type:time.Duration + type:held.Period + lint:relearnvet/timeunit where the controls pack is installed; whether the unit named where the number comes in is the unit of the sender is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits minio 67bd71b7; mimir 73ca8087; thanos 715e1604; nomad fe65d8050 -- read 2026-12-23.

```go
step := req.GetStep()                      // int64; milliseconds, and nothing here says so
d := time.Duration(step) * time.Second     // 60000 becomes 16h40m0s and not 1m0s

func (r Request) Step() time.Duration {    // the unit is named once, where the number comes in
	return time.Duration(r.stepMillis) * time.Millisecond
}
```

* **Convert at the edge, once**, and pass `time.Duration` and `time.Time` inside the program.
* **Name the unit wherever a number must stay**: `stepMillis`, `expires_at_unix`, `timeout_seconds`. That
  covers a field on the wire, an atomic, a database column and a constant.
* **Write the atomic through one function.** minio stored `UnixNano()` in one place and `Unix()` in another. A
  type with `Store(time.Time)` and `Load() time.Time` leaves one unit.
* **`GetNanos()` of a protobuf timestamp is not the time.** It is the part below one second. nomad used it.
  Call `AsTime()`.
* **`encoding/json` writes a `Duration` as nanoseconds.** `{"Timeout":30}` was read as 30ns, and `"30s"` was an
  error. Give a setting its own type with `UnmarshalText` that calls `time.ParseDuration`.
* **Test with a value for which a wrong unit gives a wrong answer.** Zero fits every unit.

Failure-mode check, for each integer that holds a time: **which line says its unit, and does the other side
agree?**

The wrap in `time.Duration(n) * time.Second` is `[R:an-integer-conversion-wraps-silently]`.

## A function that fails half-way releases what it acquired, until the moment it hands it on [R:a-failed-step-releases-what-came-before]

> Partly held by type:held.Build + lint:relearnvet/leakonerror + pack-test:heldtest.EachStepFails where the controls pack is installed; the release of what has no Close method, such as a goroutine or a map entry, and an Undo.Add that is missing is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits caddy 0bbda5c7; containerd a88ce40fd, 2b2b80f55, 9dfbcbbc4, f012617ed; etcd 702fd61ff; nats-server 0a497967; prometheus f31ada2a0 -- read 2026-12-23.

A constructor often acquires one thing and then does something else that can fail. A plain
`defer c.Close()` is wrong there, because on success the caller needs the thing open. So the early
return is written without it, and leaks.

```go
func open(addr string) (_ *Conn, err error) {
    c, err := dial(addr)
    if err != nil { return nil, err }
    defer func() {
        if err != nil { c.Close() }        // only on failure
    }()
    if err := handshake(c); err != nil {
        return nil, err                    // sets the named result, so c is closed
    }
    return c, nil                          // handed on: the caller closes it now
}
```

* **Write the failure release on the line after the acquire**, as a `defer` that reads a named error
  result. It then covers every later `return`, with the ones added next year. A panic leaves the error nil, so
  this does not close: where a caller recovers, release on a flag that only success sets.
* **Name the error result.** Without a name the `defer` reads a local variable that the `return` never
  set.
* **Say where ownership moves.** Where success is not the end of the function, use a flag such as
  `keep := false`, and set it on the line that hands the thing on.
* **Count a started goroutine as acquired.** So is a lock, a temporary file, a map entry or a
  reference count. In containerd a failed exec left its sender goroutine blocked for good, one for
  each attempt.
* **Give the release a live context** if it needs one
  (`[R:a-context-is-passed-and-honoured]`).
* **If the release fails too, record that.** Do not mark the thing as gone when it may still be there.
* **Test the failure.** Make each step fail in turn and count what is still open.

Failure-mode check, for each `return` between an acquire and the hand-over: **what is open here, and
who can still close it?**

`[R:defer-runs-when-the-function-returns]` is the case where the function keeps the thing to itself.
`[R:init-unwinds-in-reverse-what-it-did]` is the kernel-module form.

## Leave a loop with return or a label: break inside select or switch leaves only the select or switch [R:a-loop-exit-names-what-it-leaves]

> Partly held by lint:staticcheck/SA4011 where the controls pack is installed; a return or a break that drops the later items, and a break in the middle of a case is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits kubernetes 73169fc4c, b04cc4c2f; podman 5f997a70; navidrome ce0db83; dgraph 857e30f; reth c2e84609 -- read 2026-12-23.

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

## After a Scan or Next loop, ask for its error [R:a-loop-that-ends-is-asked-why]

> Partly held by lint:relearnvet/looperr + type:held.EachLine + type:held.Query where the controls pack is installed; what happens to work already done on the items before the break is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits minikube 5dd0f26cd; cockroach 3941342566; istio 650bdccf; containerd 6e638ad27; moby 745ed9686b; gitea 0e183d81f, c453d09c3; cilium e5400d7b42; pgx 5048785; tools 85bb37444, 749de1fc7 -- read 2026-12-23.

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

## An interface holding a nil pointer is not nil: return a literal nil, never a typed one [R:a-nil-pointer-in-an-interface-is-not-nil]

> Partly held by lint:relearnvet/typednil + lint:staticcheck/SA4023 where the controls pack is installed; a nil pointer that comes from a parameter, a field, a map or a call with two results is held by this instruction alone, and without the pack so is the whole rule.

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

## Return errors across package boundaries; a panic is for broken invariants, and is recovered only where a goroutine starts [R:a-panic-stays-inside-its-package]

> Partly held by lint:forbidigo + type:held.Run + lint:relearnvet/recoverdrop where the controls pack is installed; a panic from an index, a nil map or a nil pointer, and state left broken after a recover is held by this instruction alone, and without the pack so is the whole rule.

Go reports expected failures as values. A panic means the program has reached a state it cannot
reason about — an index out of range, a nil map write, a broken invariant — and it unwinds only
its own goroutine; if nothing in that goroutine recovers, **the process exits**.

* **A library returns errors.** An exported function panics only on programmer error that no
  caller could handle — and a `MustX` variant (`regexp.MustCompile`) is for constants known at
  initialisation, never for runtime input. `[R:no-unwrap-in-production]` is the same line in
  Rust.
* **`recover` works only in a deferred function in the panicking goroutine.** A recover in
  `main` or in the function that started a goroutine does not protect it. A goroutine that must
  survive bad input recovers at its own top level and turns the panic into an error with the
  stack (`runtime/debug.Stack()`).
* **`net/http` recovers a handler's panic**, logs it and drops the connection; it does not
  recover a goroutine the handler starts (`[R:every-goroutine-has-a-way-to-stop]`).
* **Recover at a boundary, then decide.** Converting a panic to an error is right where a
  request ends and its state is discarded; recovering inside shared state and carrying on keeps
  serving from whatever the panic left half-written.
* **Some failures cannot be recovered at all**: concurrent map writes and out-of-memory are
  fatal errors, not panics (`[R:shared-state-is-locked-or-owned]`).

`[R:a-panic-never-crosses-into-python]` is the same boundary for PyO3.

Failure-mode check, for every `panic` and every `go` statement: **if this panics in production,
which goroutine recovers it — or does the process exit?**

## After Put, a pooled buffer belongs to someone else: copy out what you keep [R:a-pooled-buffer-is-not-yours-after-put]

> Partly held by type:held.Buffers + lint:relearnvet/poolescape where the controls pack is installed; a callback or a called function that keeps a slice of the buffer is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits fasthttp 74a001d, 0098cd6, 7ce1896; nats-server d1b647e3, 960c45df; pebble 5ab34209; tracee 617f7026 -- read 2026-12-23.

`Put` ends your right to the memory, and nothing checks that you stopped using it. The result is not a
crash: it is another customer's data.

```go
buf := pool.Get().(*bytes.Buffer)
buf.Reset()
defer pool.Put(buf)
encode(buf, v)
return bytes.Clone(buf.Bytes())   // not buf.Bytes(): that memory goes back to the pool
```

* **Copy before you `Put`** whatever leaves the function: a return value, a map entry, a log field, a
  string made with `unsafe`.
* **Know who still holds it.** `Write` may keep the slice in a writer of your own, and an encoder may go on
  in a goroutine after `Write` returned. Wait for that to end, then `Put`.
* **When a new reader appears, ask the question again.** Pebble's buffer was safe until a new feature
  began to read it later.
* **`Reset` on `Get`, not only before `Put`.** An error path that skips the reset gives the next user your
  bytes.
* **`Put` once, on one path.** Two `Put` calls give one buffer to two users.
* **If you are not sure, do not put it back.** The garbage collector is always correct. A lost buffer
  costs an allocation.
* **Pool only after a profile shows the need**, and drop buffers that grew very large.
* **Test under `go test -race` with many goroutines**, each checking that it reads only its own data.

Failure-mode check: **after this `Put`, which slice, goroutine or caller can still reach the memory?**

Why a slice still reaches it is `[R:a-slice-shares-its-backing-array]`. In Rust the borrow checker refuses
this.

## A slice is a view onto a shared array: `append` may or may not copy, so clone when ownership changes [R:a-slice-shares-its-backing-array]

> Partly held by type:held.List + lint:relearnvet/appendshared + pack-property:heldtest.KeepsArgument where the controls pack is installed; an append to a parameter without a test, and a slice stored or returned without a copy is held by this instruction alone, and without the pack so is the whole rule.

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

## Compare two times with Equal, never with ==, and never as a map key [R:a-time-is-compared-with-equal]

> Partly held by lint:staticcheck/QF1009 + lint:relearnvet/timekey where the controls pack is installed; a comparison through any or a type parameter, and two times of different precision is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rclone c4531daa4; nats.go 5a64802; hugo b44b698e; VictoriaMetrics 86cf5b47e -- read 2026-12-23.

A `time.Time` holds an instant, a location, and sometimes a monotonic reading. `==` compares all three.

```go
t := time.Now()
b, _ := json.Marshal(t)
var back time.Time
_ = json.Unmarshal(b, &back)

t == back              // false
t.Equal(back)          // true
t == t.Round(0)        // false: only the monotonic reading went
```

Run on Go 1.27.

* **Use `Equal`, `Before`, `After` or `Compare`.** Use `IsZero` for "not set".
* **Make a map key from `t.UTC().Round(0)`**, or from `t.UnixNano()` for years 1678 to 2262. Outside them, the
  zero time included, the number wraps. A lookup with `t.UTC()` missed the entry
  stored under `t`.
* **Look for hidden comparisons**: `==` on a struct that holds a time, `reflect.DeepEqual`, a generic
  `comparable`, an `any` compared with an `any`. hugo's template functions had the last one, and the first
  repair missed one function.
* **With a `*time.Time`, `==` compares addresses.** nats.go did that, and an unchanged setting was refused as a
  changed one. Test for nil, then call `Equal`.
* **Cut both sides to the same precision before you compare** with a time that went through a database or a
  file system. `Equal` compares nanoseconds.

Failure-mode check: **would this still be equal if one side had been written to a file and read back?**

Go to `time.Since` for how long something took, because it uses the monotonic reading.

## Cut a prefix or a suffix with CutPrefix or CutSuffix: Trim, TrimLeft and TrimRight take a set of characters [R:a-trim-takes-a-set-of-characters]

> Partly held by lint:relearnvet/trimset + lint:staticcheck/SA1024 where the controls pack is installed; an affix in a variable, and one made of digits and signs only is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rclone 5d85e6bc9; ingress-nginx cfc7cbc; syncthing e6866ee9; k3s 80bc4519; tailscale ec1e67b1a; telegraf 755b2ec -- read 2026-12-23.

The second argument looks like a word and is read as a set of letters.

```go
strings.TrimLeft("www.wiki.org", "www.")        // "iki.org"
strings.TrimPrefix("www.wiki.org", "www.")      // "wiki.org"
strings.TrimRight("mason.json", ".json")        // "ma"
strings.TrimRight("node-10-1700000123", "-0123456789")   // "node": the 10 went as well

host, ok := strings.CutPrefix("www.wiki.org", "www.")    // "wiki.org", true
```

The results are from Go 1.27. A test with `www.example.org` passes with both forms.

* **Remove a fixed text with `CutPrefix` or `CutSuffix`** (1.20). They also say whether it was there.
* **Remove a variable tail by its separator**: `strings.LastIndexByte(s, '-')`, then slice.
* **Keep `Trim`, `TrimLeft` and `TrimRight` for real sets**, such as `"/"` or `" \t"`, where any number of
  them in any order may go.
* **Read a set letter by letter.** Tailscale's set of digits had no 6, and `365d` did not parse. Use
  `strings.TrimRightFunc` with a function that names the class.
* **Run `staticcheck`.** SA1024 reports a set that holds one character twice, such as `"www."` or `"uuid:"`. No
  character repeats in `".json"`, and it says nothing there. `go vet` reports neither.
* **Test with a value that begins or ends with a letter of the affix.**

Failure-mode check: **would the result be right if the rest of the text began with one of these letters?**

In Rust, `trim_start_matches` takes the whole text but removes it again and again. `strip_prefix` removes it
once.

## Every type's zero value is either valid or unreachable: a domain value is a defined type built by its constructor [R:a-zero-value-is-a-state]

> Partly held by type:private-field-and-Parse + lint:relearnvet/noliteral where the controls pack is installed; a zero value from var x T or from a field that nobody set is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits hugo 6f42cfbc; minio 0ba8c0a1; VictoriaMetrics de9481208; nats-server c9098475 -- read 2026-12-23, for what was added that day.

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

## Test for an empty string before you split it, because Split returns one empty element [R:an-empty-string-splits-into-one-element]

> Partly held by type:held.Items + lint:relearnvet/splitempty where the controls pack is installed; a split whose items are kept in a variable or passed on, and what an empty item means is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits syncthing 479712cd; delve af54701; moby 47917135da -- read 2026-12-23.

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

## Integer arithmetic and conversions wrap without error: range-check before narrowing, and size types deliberately [R:an-integer-conversion-wraps-silently]

> Partly held by lint:gosec/G115 + type:held.To + type:held.Add where the controls pack is installed; a bare +, - or * that wraps, and the negation of the lowest value is held by this instruction alone, and without the pack so is the whole rule.

Go integer arithmetic wraps on overflow, and a conversion between integer types keeps the low
bits. Neither is an error and neither panics:

```go
var n int64 = 3_000_000_000
int32(n)        // -1294967296
uint32(-1)      // compile error for a constant; for a variable, 4294967295
```

* **Range-check before narrowing**, in one function that returns an error
  (`[R:parse-wide-then-range-check]`): parse into the widest type, compare against the target's
  bounds (`math.MaxInt32`), then convert. `gosec`'s `G115` reports a narrowing conversion with
  no check.
* **Add up in a wider type than the items.** Two `uint32` weights can sum to 0. In grpc-go that made
  each share `+Inf` and a loop that never ended (609c383f).
* **Compare a length before converting or adding to it.** With `n` read from the input,
  `len(buf) < 8+n` wraps and `len(buf) < int(n)` can turn negative, so a huge length passes.
  Check `len(buf) >= 8` first, then refuse `n > uint64(len(buf)-8)`. NATS (f04c3b43) and Prometheus
  (f2c3da8ba) each shipped the wrong form.
* **`int` is 32 bits on 32-bit platforms.** Sizes and counts that can exceed 2^31 — file
  offsets, byte totals, nanosecond durations — are `int64` or `uint64` explicitly.
* **Signed for arithmetic, unsigned for bit patterns.** `uint` subtraction below zero wraps to a
  huge value, so `len(a) - len(b)` on unsigned types is a trap.
* **The lowest value stays negative.** For `math.MinInt64`, both `-n` and `n / -1` give it back unchanged, with
  no panic. Take the size as `uint64(-n)`, which is right for it too. pgx printed two minus signs (25eeda2),
  and Go's own `go/constant` had the division (af824cc606).
* **`time.Duration` is an `int64` of nanoseconds**: `time.Duration(n) * time.Second` overflows
  past about 292 years, and `time.Second * time.Duration(f)` truncates a float.
* **Where overflow must be an error**, check it: `math/bits.Add64` and `Mul64` report the carry;
  `math/big` holds unbounded integers.

Money is never a float and never an `int` that can wrap (`[R:money-is-not-a-float]`).

Failure-mode check, for every integer conversion: **what is the largest and the most negative
value that can arrive here, and does the target type hold both?**

## Go has no closed enum: make the zero constant invalid, and let a linter check every switch [R:an-iota-constant-is-not-a-closed-set]

> Partly held by lint:exhaustive + lint:relearnvet/enumconv + lint:relearnvet/enumzero where the controls pack is installed; a chain of if instead of a switch, and a parse function that lets a wrong number through is held by this instruction alone, and without the pack so is the whole rule.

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

## `defer` runs when the function returns, not the block, and a deferred Close on a written file is checked [R:defer-runs-when-the-function-returns]

> Partly held by lint:gocritic/deferInLoop + lint:errcheck + lint:relearnvet/deferarg where the controls pack is installed; a Close error that is only logged, and an argument that is itself a call is held by this instruction alone, and without the pack so is the whole rule.

`defer` schedules a call for when the **surrounding function** returns — not the loop body or
the block.

```go
for _, p := range paths {
    if err := process(p); err != nil { return err }   // each file closed per iteration
}

func process(p string) error {
    f, err := os.Open(p)
    if err != nil { return err }
    defer f.Close()                                    // runs when process returns
    ...
}
```

* **A resource opened in a loop is closed in the loop**: move the body into a function so its
  `defer` runs per iteration, or close explicitly before the next one.
* **A Close that can lose data is checked.** For a written file, `Close` (and `Sync` where
  durability matters) may report the failed write:

  ```go
  defer func() {
      if cerr := f.Close(); cerr != nil && err == nil { err = cerr }
  }()
  ```

  with a named `err` result. For a read-only file a deferred Close may ignore its error, on
  purpose and said so.
* **Arguments are evaluated at the `defer`**: `defer log.Println(time.Since(start))` logs
  almost zero. Defer a closure to read values at return time.
* **Pair every acquire with its release on the next line**: `mu.Lock(); defer mu.Unlock()`,
  `ctx, cancel := ...; defer cancel()`. An `Unlock` written by hand before each `return` is
  missing from the next `return` that someone adds. NATS fixed that in several functions at once
  (6172909b).
* **What the function hands on is released only on failure**:
  `[R:a-failed-step-releases-what-came-before]`.

`[R:close-what-you-open]` and `[R:a-with-block-owns-the-resource]` are the Java and Python forms.

Failure-mode check, for every `defer`: **when exactly does this run — and if it fails, who hears
about it?**

## Every error is checked, wrapped with `%w` and context, and matched with errors.Is or errors.As [R:every-error-is-checked-and-wrapped]

> Partly held by lint:errcheck + lint:wrapcheck + lint:errorlint where the controls pack is installed; whether the added context tells the reader which step failed and on what is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits cockroach 2c0f584e05; temporal de1164621; consul 11e7a0d54; minio dc888659; cilium 34c3f3aaf2; vault 912a9e06d -- read 2026-12-23, for what was added that day.

```go
cfg, err := os.ReadFile(path)
if err != nil {
    return Config{}, fmt.Errorf("read config %s: %w", path, err)
}
```

* **Check every error.** `_ = f.Close()` and a call whose error result is never assigned are
  both a decision to lose a failure. `errcheck` reports the second. It reports `_ =` only with
  `check-blank: true`, which is off by default. Where ignoring is genuinely right, say why on that line.
* **Assign to the `err` that is returned.** `:=` in an inner block or a closure makes a second `err`, and the
  outer one stays `nil`. In cockroach a `sync.Once` lost a failed installation this way. Declare the other
  results first and use `=`. `govet`'s `shadow` reports it. It is off by default.
* **Wrap with context, using `%w`.** The message adds what this layer knows — the path, the ID,
  the operation — and `%w` keeps the original inside it. `%v` flattens it to text, and every
  `errors.Is` above that point stops matching.
* **Match with `errors.Is` and `errors.As`**, never `err == ErrX` on a value that may be
  wrapped, and never `strings.Contains(err.Error(), ...)`. A message is for people; it changes
  without notice.
* **Handle or return, not both.** Logging an error and then returning it reports one failure
  once per layer. The layer that decides what happens next logs it.
* **Errors a caller must branch on are declared**: a sentinel `var ErrNotFound = errors.New(...)`
  for an identity, or a struct type carrying the fields, matched with `errors.As`
  (`[R:errors-name-what-failed]`). `errors.Join` (1.20+) combines several.

`[R:catch-only-what-you-can-handle]` and `[R:exceptions-name-what-failed]` are the Python and
Java forms.

Failure-mode check, for every error this function receives: **if it happens in production, does
the log line say which input, at which layer, caused it?**

## Every goroutine has an owner that waits for it and a signal that stops it [R:every-goroutine-has-a-way-to-stop]

> Partly held by type:held.Run + lint:relearnvet/rawgo + pack-test:heldtest.Stops where the controls pack is installed; a function that ignores its context, and a goroutine that a library starts is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits vault 3ba802d8d; minio 472c2d82; VictoriaMetrics 2655c02d5; etcd 625333c8b -- read 2026-12-23, for what was added that day.

`go f()` returns nothing: no handle to wait on, no way to cancel, no error. Everything a
goroutine needs to finish cleanly has to be given to it.

```go
g, ctx := errgroup.WithContext(ctx)
for _, u := range urls {
    g.Go(func() error { return fetch(ctx, u) })   // stops when ctx is cancelled
}
if err := g.Wait(); err != nil { ... }            // waits for all; first error cancels the rest
```

* **An owner waits for it.** `errgroup.Group` when the goroutines can fail, `sync.WaitGroup`
  (`wg.Go`, 1.25+) when they cannot. The function that starts goroutines returns only after
  they have finished, unless it hands them to something that outlives it and will wait.
* **A signal stops it.** Every loop and every blocking send or receive also selects on
  `ctx.Done()` (`[R:a-context-is-passed-and-honoured]`). A goroutine blocked on a channel nobody
  will ever read is leaked for the life of the process.
* **Call `wg.Add` before the `go` statement**, or use `wg.Go`. Inside the goroutine it can run after `Wait`,
  which then returns early. After shutdown has begun, `Add` must not run at all: check a closed flag and call
  `Add` under one lock. Vault, minio, etcd and VictoriaMetrics each repaired one of the two.
* **A goroutine never waits for itself.** A worker that calls the `Stop` which waits for that worker
  never returns. NATS did this on one error path (0ec3ef3a). The worker reports the failure and
  returns, and its owner does the stopping.
* **Start it after the last step that can fail**, or stop it on that failure path
  (`[R:a-failed-step-releases-what-came-before]`).
* **Bound how many run.** One goroutine per item of unbounded input is unbounded concurrency:
  `g.SetLimit(n)` or a worker pool
  (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`).
* **A panic in a goroutine ends the process.** `recover` works only in the goroutine that
  panicked, so a long-lived worker that must survive bad input recovers in its own deferred
  function (`[R:a-panic-stays-inside-its-package]`).
* **Tests check for leaks**: `go.uber.org/goleak` fails a test that leaves goroutines running.

`[R:every-task-has-an-owner]` is the Python asyncio form.

Failure-mode check, for every `go` statement: **who waits for this goroutine, and what makes it
return if the caller has gone?**

## Use filepath for files on this machine, and path for every name that another system reads [R:filepath-is-for-this-machine-only]

> Partly held by type:held.GuestPath + lint:relearnvet/remotepath where the controls pack is installed; a path for a container, a bucket or a command line that is kept in a string is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits minikube 001c4fc7b; seaweedfs 01fc31cb; hugo 4eb1650b; cli 927e4c7; act 014d71a -- read 2026-12-23.

| Go 1.27 on Windows | `filepath` | `path` |
|---|---|---|
| `Join("var", "lib", "etcd")` | `var\lib\etcd` | `var/lib/etcd` |
| `Base` of `C:\u\a.yml` | `a.yml` | `C:\u\a.yml` |
| `Match("a*", "a/b")` | **true** | false |
| `IsAbs("/etc")` | false | true |

On Linux, `filepath` gave the `path` column in all four rows.

* **Ask who opens the name.** This process, on this machine: `filepath`. A container, a cluster, a bucket, a
  URL, an archive, an `fs.FS` or `embed.FS`: `path`.
* **Give remote paths a type of their own**, such as `type GuestPath string` with its own `Join`. Then the
  compiler keeps the two apart, and a wrong import does not.
* **Convert once, where a name crosses over**: `filepath.ToSlash` on the way out, `filepath.FromSlash` or
  `filepath.Localize` on the way in. Localize also refuses a name that this system cannot hold.
* **`ToSlash` on Linux changes nothing.** A Windows path that arrives on a Linux server keeps its backslashes.
* **Build a URL with `net/url`.** `path.Join("https://h.example", "v1")` gives `https:/h.example/v1`. Use
  `url.JoinPath`.
* **Run the tests on Windows too.** For a folder that holds only remote paths, let `depguard` forbid
  `path/filepath`. minikube left a warning in the import list.

Failure-mode check, for each `Join`: **which system will open this name, and which separator does it use?**

A path from outside is cleaned first: `[R:a-path-has-one-form-before-it-is-judged]`.

## Only the sender closes a channel, once; know which channel operations block forever and which panic [R:only-the-sender-closes-a-channel]

> Partly held by type:held.Produce + type:receive-only-channel + lint:relearnvet/rawclose where the controls pack is installed; a reader that leaves early without an error, and a closed channel read without ok is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits moby fb0f15c89a, f138a5bba9; minio 7fd76dbb; traefik 09d5f597; prometheus 240ced237 -- read 2026-12-23, for what was added that day.

| Operation | nil channel | open | closed |
|---|---|---|---|
| send | blocks forever | blocks until received or buffered | **panics** |
| receive | blocks forever | blocks until sent | zero value, `ok == false` |
| close | **panics** | closes | **panics** |

* **The sender closes, exactly once**, and only to tell receivers no more values will come. A
  receiver never closes. With several senders, a coordinator closes after all have finished:
  `wg.Wait(); close(ch)`.
* **If you cannot wait for every sender, never close the data channel.** Close a separate `done`
  channel, and send with `select { case ch <- v: case <-done: }`. An open channel that nobody holds
  is collected like any other value. containerd (1dcd765fa) and NATS (698c76e9) both closed at
  shutdown, panicked on a late send, and fixed it by removing the close.
* **A channel ranged over must be closed**, or the `range` never ends.
* **Receive with `v, ok := <-ch`** where a closed channel is possible; a closed channel delivers
  zero values forever, which look like data.
* **A buffer is a capacity decision, not a fix.** Size 1 for a single result that must not
  block its sender; otherwise unbuffered, or a bound you can justify. Growing a buffer to stop a
  deadlock moves it to the day the buffer fills.
* **Make `Close` safe to call twice** with `sync.Once`. Teardown is retried after a partial failure, and
  the second `close(ch)` panics. moby, minio and traefik each had this.
* **When a channel is closed, `return` or use a label.** A `break` inside `select` leaves only the
  `select`, and the loop then spins on zero values (prometheus 240ced237, moby f138a5bba9). The general rule is
  `[R:a-loop-exit-names-what-it-leaves]`.
* **A nil channel disables a `select` case** — useful deliberately, a hang accidentally.
* **Every blocking send or receive has an exit**: a `select` that also watches `ctx.Done()`
  (`[R:a-context-is-passed-and-honoured]`).
* **A `select` with a `default` in a loop is a busy-wait** that burns a core.

Failure-mode check, for every channel: **who closes it, and what happens to each goroutine
blocked on it if the other side has already gone?**

## Data reached by two goroutines is owned by one, or guarded by a lock that is never copied [R:shared-state-is-locked-or-owned]

> Partly held by type:held.Guarded + lint:relearnvet/unlockpath + pack-test:heldtest.Hammer where the controls pack is installed; state that is in no Guarded, and a race that no test executes is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits badger 0c13869; syncthing d324b2ac; pebble b47118f1 -- read 2026-12-23, for what was added that day.

"Do not communicate by sharing memory; share memory by communicating." Where memory is shared
anyway, every access goes through the same lock.

* **One owner, or one lock.** Either a single goroutine owns the data and others ask it through
  a channel, or a `sync.Mutex` (or `RWMutex`) sits beside the data it guards, and every read and
  write — reads included — happens under it. Put the mutex in the struct directly above the
  fields it guards and say so.
* **A map is never written concurrently.** The runtime detects it and stops the process with
  `fatal error: concurrent map writes`, which `recover` cannot catch. `sync.Map` suits only two
  patterns (write-once keys, disjoint key sets); a mutex and a plain map is the default.
* **Never copy a lock.** A struct holding a `sync.Mutex` is passed by pointer and given pointer
  receivers; a copy has its own mutex and guards nothing. `go vet`'s `copylocks` reports it.
  The same holds for `sync.WaitGroup`, `sync.Once` and `atomic` types.
* **Counters and flags use `sync/atomic`'s typed values** (`atomic.Int64`, `atomic.Bool`), not
  a plain field read without a lock.
* **A plain `int64` used with `atomic.AddInt64` panics on 32-bit systems** unless it lies on a multiple of
  8 bytes, with `unaligned 64-bit atomic operation` (run with GOARCH=386, Go 1.27; `go vet` was silent).
  The typed values align themselves. lnd (19440c1e), consul (dce59d927), kubernetes (ffcf653e0), nats.go
  (377cdca) and btcd (764893c) each had to move a field to the top of its struct.
* **Hold a lock briefly**, never across I/O or a channel operation, and take several in one
  fixed order. Prometheus sent on a full channel with the lock held, and the receiver needed the
  same lock (a11e73edd).
* **Never take a read lock twice in one call chain.** Once a writer waits, a new `RLock` waits behind it,
  also in the goroutine that already has one, and nobody moves. Badger (0c13869), Syncthing (d324b2ac)
  and Pebble (b47118f1) each had it. Split off an inner function that expects the lock to be held.
* **Do not call a function you were given with the lock held.** A callback or a constructor can
  come back for the same lock. Collect what to call, unlock, then call it.
* **After unlocking, check again before you write.** Caddy deleted a failed pool entry by its key,
  when another goroutine had already replaced it (99687582).

`go test -race` is the reader for this rule (`[R:the-go-compiler-is-not-the-whole-checker]`).
`[R:the-gil-is-not-a-lock]` is the Python form.

Failure-mode check, for every variable a goroutine closure captures: **who else writes this, and
what orders their accesses?**

## vet, staticcheck, errcheck and the race detector run in the gate: `go build` passing proves little [R:the-go-compiler-is-not-the-whole-checker]

> Partly held by lint:errcheck + pack-test:go-test-race where the controls pack is installed; whether the push and the CI job run gate.sh is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tools 749de1fc7 -- read 2026-12-23, for what was added that day.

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

## The `go` line in go.mod decides language semantics, including whether a loop variable is per iteration [R:the-go-directive-decides-loop-semantics]

> Partly held by lint:relearnvet/loopversion where the controls pack is installed; a package that does not build on the checking system, and a nested module where nobody runs the check is held by this instruction alone, and without the pack so is the whole rule.

Since Go 1.22 each iteration of a `for` loop has its own variable, so a closure or goroutine
started in the loop captures that iteration's value. The new meaning applies only to packages
in a module whose `go.mod` says `go 1.22` or later. Below that, one variable is shared by every
iteration:

```go
for _, job := range jobs {
    go func() { run(job) }()   // go 1.22+: each job. go 1.21 or lower: usually the last job, many times
}
```

* **Keep the `go` directive at or above 1.22**, and treat lowering it as a change in language
  semantics, not a compatibility tweak.
* **Look for `//go:build go1.x` lines too.** One that names a version below 1.22, such as `go1.15`, compiles
  that file with the loops of Go 1.21, also in a module that says `go 1.27`. syncthing has one in
  `lib/connections/quic_dial.go`, in a module at 1.26.2.
* **Code copied between modules carries the reader's assumption, not the semantics.** Before
  moving loop code into a module with an older directive, check the directive.
* **Know what the directive also sets**: since 1.21 it is a minimum toolchain requirement, and
  the `toolchain` line may select a newer compiler; neither changes which semantics apply.
* **Pass the value explicitly where clarity matters** — `go run(job)` or a parameter — so the
  meaning does not depend on the module at all.

`go vet`'s `loopclosure` reports a capture in modules below 1.22 only when the `go` or `defer` statement is the
last one in the loop. With a line after it, and for a closure kept in a slice, it said nothing.

`[R:a-closure-binds-the-name-not-the-value]` is the same hazard in Python, which has no
directive to fix it.

Failure-mode check, for every closure created in a loop: **which `go` version does this
module's go.mod declare?**

<!-- relearn:generated v0.8.0 sha256=defc45d6185256d656bae8902459a0bb1a3315796002fadadafb8dc2d2fe11cf rules=R:a-context-is-passed-and-honoured,R:a-duration-keeps-its-unit,R:a-failed-step-releases-what-came-before,R:a-loop-exit-names-what-it-leaves,R:a-loop-that-ends-is-asked-why,R:a-nil-pointer-in-an-interface-is-not-nil,R:a-panic-stays-inside-its-package,R:a-pooled-buffer-is-not-yours-after-put,R:a-slice-shares-its-backing-array,R:a-time-is-compared-with-equal,R:a-trim-takes-a-set-of-characters,R:a-zero-value-is-a-state,R:an-empty-string-splits-into-one-element,R:an-integer-conversion-wraps-silently,R:an-iota-constant-is-not-a-closed-set,R:defer-runs-when-the-function-returns,R:every-error-is-checked-and-wrapped,R:every-goroutine-has-a-way-to-stop,R:filepath-is-for-this-machine-only,R:only-the-sender-closes-a-channel,R:shared-state-is-locked-or-owned,R:the-go-compiler-is-not-the-whole-checker,R:the-go-directive-decides-loop-semantics -- DO NOT EDIT; regenerate with `relearn build` -->
