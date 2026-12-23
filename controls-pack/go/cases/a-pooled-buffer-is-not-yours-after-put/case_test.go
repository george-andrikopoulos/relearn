package cases

import (
	"bytes"
	"fmt"
	"testing"

	"example.com/controls/held"
	"example.com/controls/heldtest"
)

func TestHitRender(t *testing.T) { // hit: race WARNING: DATA RACE
	heldtest.Hammer(t, 8, func(n int) {
		if b := HitRender(n); string(b) != fmt.Sprintf("customer %d", n) {
			t.Errorf("worker %d read %q", n, b)
		}
	})
}

func TestCleanRender(t *testing.T) {
	heldtest.Hammer(t, 8, func(n int) {
		if b, err := Render(n); err != nil || string(b) != fmt.Sprintf("customer %d", n) {
			t.Errorf("worker %d read %q, %v", n, b, err)
		}
	})
}

// With Poison a kept slice shows in one run and without a second user.
func TestHitKept(t *testing.T) { // hit: test kept memory reads "\xdb\xdb"
	pool, kept := held.Buffers{Poison: true}, []byte(nil)
	if _, err := pool.Bytes(func(b *bytes.Buffer) error { b.WriteString("ab"); kept = b.Bytes(); return nil }); err != nil {
		t.Fatal(err)
	}
	if string(kept) != "ab" {
		t.Fatalf("kept memory reads %q", kept)
	}
}
