package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitBounded(t *testing.T) { // hit: test 4 bytes of input reserved
	heldtest.Bounded(t, []byte{4, 0, 0, 0}, 4<<20, func(b []byte) { HitFrame(b) })
}

func FuzzHitCut(f *testing.F) { // hit: fuzz slice bounds out of range
	f.Add([]byte{0, 1, 'a'})
	f.Fuzz(func(t *testing.T, b []byte) { heldtest.Bounded(t, b, 4<<20, func(b []byte) { HitCut(b) }) })
}

func FuzzCleanFrame(f *testing.F) {
	f.Add([]byte{0, 0, 0, 1, 'a'})
	f.Add([]byte{255, 255, 255, 255})
	f.Fuzz(func(t *testing.T, b []byte) { heldtest.Bounded(t, b, 4<<20, func(b []byte) { _, _ = Frame(b) }) })
}
