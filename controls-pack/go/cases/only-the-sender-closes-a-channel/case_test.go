package cases

import (
	"context"
	"errors"
	"testing"
	"testing/synctest"

	"example.com/controls/held"
)

func TestHitTwice(t *testing.T) { // hit: test close of closed channel
	done := make(chan struct{})
	HitClose(done)
	HitClose(done)
}

func TestCleanProduce(t *testing.T) {
	sum := 0
	if err := Numbers(t.Context(), 10, func(v int) { sum += v }); err != nil || sum != 45 {
		t.Fatal(sum, err)
	}
	var stop held.Signal
	stop.Give()
	stop.Give()
	<-stop.Done()
	left := errors.New("the reader left")
	synctest.Test(t, func(t *testing.T) { // a reader that leaves with an error ends the sender
		err := held.Run(t.Context(), 2, func(_ context.Context, s *held.Scope) error {
			in, err := held.Produce(s, 0, func(_ context.Context, emit func(int) error) error {
				for {
					if err := emit(1); err != nil {
						return err
					}
				}
			})
			if err != nil {
				return err
			}
			<-in
			return left
		})
		if !errors.Is(err, left) {
			t.Error(err)
		}
	})
}
