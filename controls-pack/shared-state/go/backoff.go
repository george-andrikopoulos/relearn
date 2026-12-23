// Package fieldcontrols holds the Go forms of controls that Rust can put in a type.
package fieldcontrols

import (
	"errors"
	"sync"
	"time"
)

// Wait doubles first, attempt times, and never leaves first..limit. The limit is tested before the sum.
func Wait(first, limit time.Duration, attempt uint) time.Duration {
	if first <= 0 || first >= limit {
		return limit
	}
	d := first
	for range attempt {
		if d > limit/2 {
			return limit
		}
		d *= 2
	}
	return d
}

// ErrWorkerStopped answers a job that nobody finished.
var ErrWorkerStopped = errors.New("worker stopped")

// Result is what a waiter gets: exactly one, always.
type Result[T any] struct {
	Value T
	Err   error
}

// Job carries its own reply. The channel has room for one, so an answer never blocks.
type Job[In, Out any] struct {
	In    In
	reply chan Result[Out]
	once  sync.Once
}

// NewJob makes a job and the channel its caller waits on.
func NewJob[In, Out any](in In) (*Job[In, Out], <-chan Result[Out]) {
	j := &Job[In, Out]{In: in, reply: make(chan Result[Out], 1)}
	return j, j.reply
}

func (j *Job[In, Out]) answer(r Result[Out]) { j.once.Do(func() { j.reply <- r }) }

// Work is the only loop: a deferred answer covers each job, and each job left in the queue.
// handle returns its answer; it cannot forget it, also when it panics.
func Work[In, Out any](jobs <-chan *Job[In, Out], handle func(In) (Out, error)) {
	defer func() {
		for j := range jobs { // the sender closes jobs; until then, late jobs are answered too
			j.answer(Result[Out]{Err: ErrWorkerStopped})
		}
	}()
	for j := range jobs {
		func() {
			defer j.answer(Result[Out]{Err: ErrWorkerStopped})
			v, err := handle(j.In)
			j.answer(Result[Out]{v, err})
		}()
	}
}

// Locked runs f under mu and what f returned after the unlock.
func Locked(mu *sync.Mutex, f func() (after func())) {
	if after := func() func() { mu.Lock(); defer mu.Unlock(); return f() }(); after != nil {
		after()
	}
}
