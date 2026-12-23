package cases

import (
	"io"
	"testing"

	"example.com/controls/heldtest"
)

func TestHitBreak(t *testing.T) { // hit: test the source broke and parse reported success
	heldtest.HearsABreak(t, "a\nb\n", func(r io.Reader) error { HitNever(r); return nil })
}

func TestCleanBreak(t *testing.T) {
	heldtest.HearsABreak(t, "a\nb\n", func(r io.Reader) error { _, err := Lines(r); return err })
}
