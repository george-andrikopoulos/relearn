package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitRace(t *testing.T) { // hit: race WARNING: DATA RACE
	n := 0
	heldtest.Hammer(t, 2, func(int) { n++ })
}

func TestCleanRace(t *testing.T) {
	var n [2]int
	heldtest.Hammer(t, 2, func(i int) { n[i]++ })
}
