package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitBuild(t *testing.T) { // hit: test step 2 failed and 1 things stayed open
	heldtest.EachStepFails(t, func(f *heldtest.Faults) error { _, err := hitBuild(f); return err })
}

func TestCleanBuild(t *testing.T) {
	heldtest.EachStepFails(t, func(f *heldtest.Faults) error { _, err := build(f); return err })
}
