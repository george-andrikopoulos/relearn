package cases

import (
	"context"
	"testing"

	"example.com/controls/heldtest"
)

func TestHitWait(t *testing.T) { // hit: test deadlock
	heldtest.Stops(t, func(ctx context.Context) { HitWait(ctx, make(chan int)) })
}

func TestCleanWait(t *testing.T) {
	heldtest.Stops(t, func(ctx context.Context) { _, _ = Wait(ctx, make(chan int)) })
}
