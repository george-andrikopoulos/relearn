package cases

import "testing"

func check(t *testing.T, fs []func() int) {
	for i, f := range fs {
		if f() != i {
			t.Fatalf("closure %d gave %d", i, f())
		}
	}
}

func TestHitEach(t *testing.T) { // hit: test closure 0 gave 2
	check(t, HitEach([]int{0, 1, 2}))
}

func TestCleanEach(t *testing.T) { check(t, Each([]int{0, 1, 2})) }
