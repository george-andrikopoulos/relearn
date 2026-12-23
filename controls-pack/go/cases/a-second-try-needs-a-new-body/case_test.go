package cases

import (
	"testing"

	"example.com/controls/heldtest"
)

func TestHitSend(t *testing.T) { // hit: test try 2 sent "", want "order 8"
	heldtest.ResendsTheBody(t, "order 8", func(url string) { HitSameBody(t.Context(), url, "order 8") })
}

func TestCleanSend(t *testing.T) {
	heldtest.ResendsTheBody(t, "order 8", func(url string) {
		if _, err := Send(t.Context(), url, "order 8"); err != nil {
			t.Error(err)
		}
	})
}
