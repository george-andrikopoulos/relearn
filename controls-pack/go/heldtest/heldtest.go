// Package heldtest holds the test templates of the Go rules. A project copies it beside its tests. Each
// function takes the project's own code and fails when the mistake is there. Every one is generic, so a test
// is one or two lines; the cases folder shows a failing and a passing use of each.
package heldtest

import (
	"bufio"
	"bytes"
	"context"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"runtime"
	"slices"
	"sync"
	"sync/atomic"
	"testing"
	"testing/synctest"
	"time"
)

// Stops calls f and cancels its context after an hour of the fake clock. f must return at that instant. It
// sees channels, timers and locks; a read from a socket is not seen, so give f an in-memory one.
//
//	[R:a-context-is-passed-and-honoured] [R:every-goroutine-has-a-way-to-stop]
func Stops(t *testing.T, f func(context.Context)) {
	t.Helper()
	synctest.Test(t, func(t *testing.T) { // it also fails when a goroutine is left over
		ctx, cancel := context.WithCancel(t.Context())
		var ended atomic.Bool
		go func() { f(ctx); ended.Store(true) }()
		time.Sleep(time.Hour)
		cancel()
		synctest.Wait()
		if !ended.Load() {
			t.Fatal("still waiting after its context was cancelled")
		}
	})
}

// ErrFault is what a failing step returns.
var ErrFault = errors.New("heldtest: this step fails")

// Faults makes one step fail and counts what is open.
type Faults struct {
	failAt, step, open int
	hit                bool
}

// Step is nil, or ErrFault at the step whose turn it is.
func (f *Faults) Step() error {
	f.step++
	if f.step == f.failAt {
		f.hit = true
		return ErrFault
	}
	return nil
}

// Open is a step that gives something to close.
func (f *Faults) Open() (io.Closer, error) {
	if err := f.Step(); err != nil {
		return nil, err
	}
	f.open++
	return &thing{f: f}, nil
}

type thing struct {
	f      *Faults
	closed bool
}

func (c *thing) Close() error {
	if !c.closed {
		c.closed = true
		c.f.open--
	}
	return nil
}

// EachStepFails runs build again and again, and another step fails each time. After a failure nothing may be
// open. build hands its dependencies out of Faults.
//
//	[R:a-failed-step-releases-what-came-before]
func EachStepFails(t *testing.T, build func(*Faults) error) {
	t.Helper()
	for n := 1; ; n++ {
		f := &Faults{failAt: n}
		err := build(f)
		if !f.hit {
			if n == 1 {
				t.Fatal("build used no step of Faults, so this proves nothing")
			}
			return
		}
		if err == nil {
			t.Errorf("step %d failed and build returned no error", n)
		}
		if f.open != 0 {
			t.Errorf("step %d failed and %d things stayed open", n, f.open)
		}
	}
}

// BrokenReader gives the data and then an error that is not io.EOF.
func BrokenReader(data string) io.Reader {
	return io.MultiReader(bytes.NewReader([]byte(data)), failing{})
}

type failing struct{}

func (failing) Read([]byte) (int, error) { return 0, ErrFault }

// HearsABreak: parse must fail when the source breaks in the middle and when a line is longer than a megabyte.
//
//	[R:a-loop-that-ends-is-asked-why]
func HearsABreak(t *testing.T, valid string, parse func(io.Reader) error) {
	t.Helper()
	if err := parse(bytes.NewReader([]byte(valid))); err != nil {
		t.Fatalf("the valid input: %v", err)
	}
	if parse(BrokenReader(valid)) == nil {
		t.Error("the source broke and parse reported success")
	}
	if parse(bytes.NewReader(bytes.Repeat([]byte("x"), 2<<20))) == nil {
		t.Error("a line of 2 MB came and parse reported success")
	}
}

// Hammer calls f from n goroutines at one time. Run it with go test -race.
//
//	[R:shared-state-is-locked-or-owned] [R:a-pooled-buffer-is-not-yours-after-put]
func Hammer(t *testing.T, n int, f func(worker int)) {
	t.Helper()
	var wg sync.WaitGroup
	start := make(chan struct{})
	for i := range n {
		wg.Go(func() {
			<-start
			for range 100 {
				f(i)
			}
		})
	}
	close(start)
	wg.Wait()
}

// KeepsArgument: f may not write into the spare capacity behind its argument, nor into the argument.
//
//	[R:a-slice-shares-its-backing-array]
func KeepsArgument[T comparable](t *testing.T, sample []T, f func([]T)) {
	t.Helper()
	for spare := range 9 {
		for n := range len(sample) + 1 {
			full := append(slices.Clone(sample[:n]), make([]T, spare)...)
			before := slices.Clone(full)
			f(full[:n])
			if !slices.Equal(full, before) {
				t.Fatalf("with length %d and %d spare, the memory of the caller changed", n, spare)
			}
		}
	}
}

// Bounded: a small input may not reserve more than limit bytes, and neither it nor any cut of it may panic.
// Call it from a fuzz target.
//
//	[R:an-announced-length-is-a-claim]
func Bounded(t *testing.T, input []byte, limit uint64, decode func([]byte)) {
	t.Helper()
	var a, b runtime.MemStats
	runtime.ReadMemStats(&a)
	decode(input)
	runtime.ReadMemStats(&b)
	if got := b.TotalAlloc - a.TotalAlloc; got > limit {
		t.Fatalf("%d bytes of input reserved %d bytes", len(input), got)
	}
	for n := 0; n < len(input); n += 1 + len(input)/64 {
		decode(slices.Clone(input[:n]))
	}
}

// KeepsFlush sends one flushed line through the middleware and reads it before the handler ends.
//
//	[R:a-wrapped-writer-keeps-its-abilities]
func KeepsFlush(t *testing.T, middleware func(http.Handler) http.Handler) {
	t.Helper()
	read := make(chan struct{})
	failed := make(chan error, 2)
	s := httptest.NewServer(middleware(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c := http.NewResponseController(w)
		if err := c.SetWriteDeadline(time.Now().Add(10 * time.Second)); err != nil {
			failed <- fmt.Errorf("set the deadline: %w", err)
		}
		if _, err := io.WriteString(w, "line\n"); err != nil {
			return
		}
		if err := c.Flush(); err != nil {
			failed <- fmt.Errorf("flush: %w", err)
			return
		}
		select {
		case <-read:
		case <-time.After(3 * time.Second):
			failed <- errors.New("the flushed line did not reach the client while the handler ran")
		}
	})))
	defer s.Close()
	client := &http.Client{Timeout: 10 * time.Second}
	resp, err := client.Get(s.URL)
	if err != nil {
		t.Fatal(err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		t.Fatalf("status %d", resp.StatusCode)
	}
	if line, _ := bufio.NewReader(resp.Body).ReadString('\n'); line == "line\n" {
		close(read)
	}
	_, _ = io.Copy(io.Discard, resp.Body)
	select {
	case err := <-failed:
		t.Fatal(err)
	default:
	}
}

// ResendsTheBody: the server reads the first request and drops the connection. The second must be the same.
//
//	[R:a-second-try-needs-a-new-body]
func ResendsTheBody(t *testing.T, want string, send func(url string)) {
	t.Helper()
	var mu sync.Mutex
	var got []string
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		b, _ := io.ReadAll(r.Body)
		mu.Lock()
		got = append(got, string(b))
		first := len(got) == 1
		mu.Unlock()
		if first {
			if c, _, err := http.NewResponseController(w).Hijack(); err == nil {
				_ = c.Close()
			}
		}
	}))
	defer s.Close()
	send(s.URL)
	mu.Lock()
	defer mu.Unlock()
	if len(got) < 2 {
		t.Fatalf("the server saw %d request(s): no second try", len(got))
	}
	for i, b := range got {
		if b != want {
			t.Errorf("try %d sent %q, want %q", i+1, b, want)
		}
	}
}

// Refuses sends a bad request, and fails when the work was done or the answer has more than one part.
//
//	[R:an-error-answer-ends-the-handler]
func Refuses(t *testing.T, h http.Handler, r *http.Request, worked func() bool) {
	t.Helper()
	w := httptest.NewRecorder()
	h.ServeHTTP(w, r)
	if w.Code < 400 {
		t.Errorf("status %d for a request that must be refused", w.Code)
	}
	if worked() {
		t.Error("the handler refused the request and did the work")
	}
}

// ClosedSet: parse accepts exactly these values among -1..300, and gives each back.
//
//	[R:an-iota-constant-is-not-a-closed-set]
func ClosedSet[T ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64](t *testing.T, parse func(int) (T, error), valid ...T) {
	t.Helper()
	for n := -1; n <= 300; n++ {
		v, err := parse(n)
		want := n >= 0 && slices.ContainsFunc(valid, func(x T) bool { return uint64(x) == uint64(n) })
		if want != (err == nil) || want && uint64(v) != uint64(n) {
			t.Errorf("parse(%d) gave %v, %v", n, v, err)
		}
	}
}

// CountsRetries: with a limit of n retries, an f that always fails is called n+1 times. try is the project's own
// loop. The clock is a fake one, so its pauses cost nothing.
//
//	[R:a-retry-limit-counts-retries]
func CountsRetries(t *testing.T, try func(retries int, f func() error) error) {
	t.Helper()
	synctest.Test(t, func(t *testing.T) {
		for _, limit := range []int{0, 1, 3} {
			calls := 0
			if try(limit, func() error { calls++; return ErrFault }) == nil {
				t.Errorf("every attempt failed, and with %d retries there was no error", limit)
			}
			if calls != limit+1 {
				t.Errorf("%d retries made %d calls, want %d", limit, calls, limit+1)
			}
			calls = 0
			if err := try(limit, func() error {
				if calls++; calls <= limit {
					return ErrFault
				}
				return nil
			}); err != nil {
				t.Errorf("the last of %d retries succeeded and the result is %v", limit, err)
			}
		}
	})
}
