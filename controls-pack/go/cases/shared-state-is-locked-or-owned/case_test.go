package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitRacy(t *testing.T) { // hit: race WARNING: DATA RACE
	c := &HitCounter{m: map[string]int{"a": 1, "b": 1}}
	heldtest.Hammer(t, 2, func(n int) { c.Racy([]string{"a", "b"}[n]) })
}

func TestCleanCounter(t *testing.T) {
	c := NewCounter()
	heldtest.Hammer(t, 8, func(int) { c.Add("a") })
	if c.Get("a") != 800 {
		t.Fatal(c.Get("a"))
	}
}
