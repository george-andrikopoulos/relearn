package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitClosed(t *testing.T) { // hit: test parse(300) gave 300, <nil>
	heldtest.ClosedSet(t, func(n int) (HitState, error) { return HitFrom(n), nil }, HitActive, HitClosed)
}

func TestCleanClosed(t *testing.T) { heldtest.ClosedSet(t, ParseState, StatePending, StateActive) }
