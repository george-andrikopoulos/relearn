package held

import (
	"bytes"
	"errors"
	"iter"
	"slices"
	"sync"
)

// Guarded is a value that can be reached only with its lock held. vet copylocks reports a copy.
//
//	[R:shared-state-is-locked-or-owned]
type Guarded[T any] struct {
	mu sync.Mutex
	v  T
}

// Guard takes the value over.
func Guard[T any](v T) *Guarded[T] { return &Guarded[T]{v: v} }

// With runs f with the lock held. f keeps no pointer into the value, and does not wait for anything.
func (g *Guarded[T]) With(f func(*T)) {
	g.mu.Lock()
	defer g.mu.Unlock()
	f(&g.v)
}

// From runs f with the lock held and gives its result, which is a copy.
func From[T, R any](g *Guarded[T], f func(*T) R) R {
	g.mu.Lock()
	defer g.mu.Unlock()
	return f(&g.v)
}

// List is a slice that nobody can write to or append to. It is copied when it is made and when it is given out.
//
//	[R:a-slice-shares-its-backing-array]
type List[T any] struct{ items []T }

// ListOf copies the items.
func ListOf[T any](items ...T) List[T] { return List[T]{slices.Clone(items)} }

// Len is the number of items.
func (l List[T]) Len() int { return len(l.items) }

// At gives a copy of one item.
func (l List[T]) At(i int) T { return l.items[i] }

// All ranges over copies of the items.
func (l List[T]) All() iter.Seq2[int, T] { return slices.All(l.items) }

// Slice gives a new slice.
func (l List[T]) Slice() []T { return slices.Clone(l.items) }

// With gives a new list with more items. The old one stays as it was.
func (l List[T]) With(items ...T) List[T] { return List[T]{slices.Concat(l.items, items)} }

// Buffers is a pool whose memory cannot leave: the caller gets a copy.
//
//	[R:a-pooled-buffer-is-not-yours-after-put]
type Buffers struct {
	pool sync.Pool
	// Poison overwrites a buffer when it goes back. Set it in tests: a slice that somebody kept then shows
	// 0xDB in every run, and not one time in a thousand.
	Poison bool
}

const keepAtMost = 64 << 10

// Bytes runs f on an empty buffer and gives a copy of what f wrote.
func (b *Buffers) Bytes(f func(*bytes.Buffer) error) (out []byte, err error) {
	buf, ok := b.pool.Get().(*bytes.Buffer)
	if !ok {
		buf = new(bytes.Buffer)
	}
	buf.Reset()
	if err := f(buf); err != nil {
		return nil, err // the buffer is left to the garbage collector: f may have given it away
	}
	out = bytes.Clone(buf.Bytes())
	if b.Poison {
		all := buf.Bytes()
		for i := range all {
			all[i] = 0xDB
		}
	}
	if buf.Cap() <= keepAtMost {
		b.pool.Put(buf)
	}
	return out, nil
}

// Undo collects the releases of what was acquired. Only Build makes one.
type Undo struct{ steps []func() error }

// Add names the release of a thing, on the line after the thing was acquired.
func (u *Undo) Add(release func() error) { u.steps = append(u.steps, release) }

// Build runs f. When f fails or panics, every release that it added runs, the last one first, and an error of a
// release joins the error of f. When f succeeds, the caller owns the result and nothing is released.
//
//	[R:a-failed-step-releases-what-came-before]
func Build[T any](f func(*Undo) (T, error)) (_ T, err error) {
	u, done := &Undo{}, false
	defer func() {
		if done {
			return
		}
		for _, release := range slices.Backward(u.steps) {
			err = errors.Join(err, release())
		}
	}()
	v, err := f(u)
	if err != nil {
		var zero T
		return zero, err
	}
	done = true
	return v, nil
}
