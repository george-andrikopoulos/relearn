package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitExtend(t *testing.T) { // hit: test the memory of the caller changed
	heldtest.KeepsArgument(t, []int{1, 2, 3}, func(a []int) { HitExtend(a) })
}

func TestCleanExtend(t *testing.T) {
	heldtest.KeepsArgument(t, []int{1, 2, 3}, func(a []int) { Extend(a) })
}
