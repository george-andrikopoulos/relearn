package cases

import "context"

func HitClose(done chan struct{}) { close(done) } // hit: rawclose

func HitSend(ctx context.Context, out chan int) { out <- 1 } // hit: ctxblock

func HitSpin(in chan int) (n int) {
	for {
		select {
		case _, ok := <-in:
			n++
			if !ok {
				break // hit: staticcheck/SA4011
			}
		}
	}
}

func HitBusy(in chan int) int {
	for {
		select {
		case v := <-in:
			return v
		default: // hit: staticcheck/SA5004
		}
	}
}
