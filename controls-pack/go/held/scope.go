// Package held is a small library that a project copies, to internal/held for example. Each type makes one
// mistake of the Go rules impossible or loud. The linters in .golangci.yml forbid the raw form outside it.
// It needs only the standard library, and Go 1.27 for encoding/json/v2.
package held

import (
	"context"
	"errors"
	"fmt"
	"runtime/debug"
	"sync"
)

// PanicError is a panic that a goroutine of a Scope turned into an error.
type PanicError struct {
	value any
	stack []byte
}

func (e *PanicError) Error() string { return fmt.Sprintf("panic: %v\n%s", e.value, e.stack) }

// Unwrap gives the panic value when it was an error.
func (e *PanicError) Unwrap() error {
	err, ok := e.value.(error)
	if !ok {
		return nil
	}
	return err
}

func try(ctx context.Context, f func(context.Context) error) (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = &PanicError{r, debug.Stack()}
		}
	}()
	return f(ctx)
}

// Scope owns goroutines. Only Run makes one, and Run returns after all of them have ended.
type Scope struct {
	ctx    context.Context //nolint:containedctx // the scope ends before Run returns
	cancel context.CancelCauseFunc
	slots  chan struct{}

	mu     sync.Mutex // guards the fields below
	wg     sync.WaitGroup
	closed bool
	err    error
}

// ErrScopeEnded is the error of Go after Run has begun to return.
var ErrScopeEnded = errors.New("held: the scope has ended")

// Run gives body a scope with at most limit goroutines, waits for every one, and returns the first error.
// That error cancels the context of the others. A panic is an error too.
//
//	[R:every-goroutine-has-a-way-to-stop] [R:a-panic-stays-inside-its-package]
func Run(ctx context.Context, limit int, body func(context.Context, *Scope) error) error {
	ctx, cancel := context.WithCancelCause(ctx)
	defer cancel(nil)
	s := &Scope{ctx: ctx, cancel: cancel, slots: make(chan struct{}, max(limit, 1))}
	s.fail(try(ctx, func(ctx context.Context) error { return body(ctx, s) }))
	s.wg.Wait()
	s.mu.Lock()
	defer s.mu.Unlock()
	s.closed = true
	return s.err
}

func (s *Scope) fail(err error) {
	if err == nil {
		return
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.err == nil {
		s.err = err
		s.cancel(err)
	}
}

// Go starts f when a slot is free. It starts nothing after the scope was cancelled, and then says why.
func (s *Scope) Go(f func(context.Context) error) error {
	select {
	case s.slots <- struct{}{}:
	case <-s.ctx.Done():
		return context.Cause(s.ctx)
	}
	if err := s.enter(); err != nil {
		<-s.slots
		return err
	}
	go func() {
		defer s.wg.Done()
		defer func() { <-s.slots }()
		s.fail(try(s.ctx, f))
	}()
	return nil
}

func (s *Scope) enter() error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return ErrScopeEnded
	}
	s.wg.Add(1)
	return nil
}

// Produce runs send in the scope and gives the reader a channel that it can only receive from. The channel is
// closed once, after send returned, and emit gives up when the scope is cancelled. A producer with several
// senders starts them in a Run of its own, so all have ended before the close.
//
//	[R:only-the-sender-closes-a-channel]
func Produce[T any](s *Scope, buffer int, send func(ctx context.Context, emit func(T) error) error) (<-chan T, error) {
	ch := make(chan T, buffer)
	err := s.Go(func(ctx context.Context) error {
		defer close(ch)
		return send(ctx, func(v T) error {
			select {
			case ch <- v:
				return nil
			case <-ctx.Done():
				return context.Cause(ctx)
			}
		})
	})
	if err != nil {
		return nil, err
	}
	return ch, nil
}

// Signal is a stop that may be given twice, from anywhere. Its zero value is ready.
type Signal struct {
	mu    sync.Mutex
	ch    chan struct{}
	given bool
}

func (s *Signal) channel() chan struct{} {
	if s.ch == nil {
		s.ch = make(chan struct{})
	}
	return s.ch
}

// Done is closed after Give.
func (s *Signal) Done() <-chan struct{} {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.channel()
}

// Give gives the signal. The second call does nothing.
func (s *Signal) Give() {
	s.mu.Lock()
	defer s.mu.Unlock()
	if !s.given {
		s.given = true
		close(s.channel())
	}
}
