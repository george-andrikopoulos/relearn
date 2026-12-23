package cases

import (
	"context"
	"errors"
	"sync/atomic"
	"testing"
	"testing/synctest"
	"time"

	"go.uber.org/goleak"

	"example.com/controls/held"
	"example.com/controls/heldtest"
)

func TestHitDeaf(t *testing.T) { // hit: test deadlock
	heldtest.Stops(t, func(ctx context.Context) { HitDeaf(ctx, func() {}); select {} })
}

func TestCleanPoll(t *testing.T) {
	heldtest.Stops(t, func(ctx context.Context) { Poll(ctx, time.Minute, func() {}) })
}

func TestHitLeak(t *testing.T) { // hit: test found unexpected goroutines
	defer goleak.VerifyNone(t)
	HitLeak(t.Context())
}

func TestCleanRun(t *testing.T) {
	defer goleak.VerifyNone(t)
	var now, most atomic.Int64
	urls := make([]string, 50)
	if err := Each(t.Context(), urls, func(context.Context, string) error {
		n := now.Add(1)
		defer now.Add(-1)
		for m := most.Load(); n > m && !most.CompareAndSwap(m, n); m = most.Load() {
		}
		time.Sleep(time.Millisecond)
		return nil
	}); err != nil || most.Load() > 8 || most.Load() < 2 {
		t.Fatal(err, most.Load())
	}
	boom := errors.New("boom")
	synctest.Test(t, func(t *testing.T) { // the first error ends the others, and Run waits for them
		var scope *held.Scope
		err := held.Run(t.Context(), 8, func(_ context.Context, s *held.Scope) error {
			scope = s
			for range 5 {
				_ = s.Go(func(ctx context.Context) error { <-ctx.Done(); return nil })
			}
			return s.Go(func(context.Context) error { return boom })
		})
		if !errors.Is(err, boom) {
			t.Error(err)
		}
		if err := scope.Go(func(context.Context) error { return nil }); err == nil {
			t.Error("an ended scope started a goroutine")
		}
	})
}
