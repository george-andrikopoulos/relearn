package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitTry(t *testing.T) { // hit: test 1 retries made 1 calls, want 2
	heldtest.CountsRetries(t, HitTry)
}

func TestCleanTry(t *testing.T) { heldtest.CountsRetries(t, Try) }
