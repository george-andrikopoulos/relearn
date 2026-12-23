package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitFlush(t *testing.T) { // hit: test feature not supported
	heldtest.KeepsFlush(t, HitLog)
}

func TestCleanFlush(t *testing.T) { heldtest.KeepsFlush(t, Log) }
