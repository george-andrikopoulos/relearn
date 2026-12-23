package cases

import (
	"net/http/httptest"
	"testing"

	"example.com/controls/heldtest"
)

func TestHitRemove(t *testing.T) { // hit: test the handler refused the request and did the work
	done := false
	heldtest.Refuses(t, HitRemove(func(string) { done = true }), httptest.NewRequest("DELETE", "/", nil), func() bool { return done })
}

func TestCleanRemove(t *testing.T) {
	done := false
	heldtest.Refuses(t, Remove(func(string) { done = true }), httptest.NewRequest("DELETE", "/", nil), func() bool { return done })
}
