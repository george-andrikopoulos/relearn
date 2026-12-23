package cases

import (
	"context"
	"errors"
	"strings"
	"testing"

	"example.com/controls/held"
)

func TestHitOther(t *testing.T) { // hit: test panic: boom
	HitOther(func() { panic("boom") })
	select {}
}

func TestCleanWork(t *testing.T) {
	err := Work(t.Context(), func(context.Context) error { panic("boom") })
	if _, ok := errors.AsType[*held.PanicError](err); !ok || !strings.Contains(err.Error(), "boom") {
		t.Fatal(err)
	}
}
