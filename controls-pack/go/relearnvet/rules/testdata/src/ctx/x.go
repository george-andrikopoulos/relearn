package ctx

import (
	"context"
	"time"
)

func bare(ctx context.Context, in, out chan int) {
	v := <-in               // want `a bare receive`
	out <- v                // want `a bare send`
	time.Sleep(time.Second) // want `time.Sleep does not end`
	select {                // want `no case for ctx.Done`
	case v := <-in:
		_ = v
	case out <- 1:
	}
}

func inLiteral(ctx context.Context, out chan int) func() {
	return func() { out <- 1 } // want `a bare send`
}

func watched(ctx context.Context, in, out chan int) error {
	select {
	case v := <-in:
		_ = v
	case <-ctx.Done():
		return ctx.Err()
	}
	select {
	case out <- 1:
	default:
	}
	one := make(chan int, 1)
	one <- 1
	<-ctx.Done()
	return nil
}

func waitsForItsOwn(ctx context.Context) int {
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	res := make(chan int)
	go func() { <-ctx.Done(); close(res) }()
	cancel()
	return <-res
}

func noContext(in chan int) int { return <-in }

func allowed(ctx context.Context, in chan int) int {
	//relearn:allow ctxblock the sender is this process and never stops
	return <-in
}

func noReason(ctx context.Context, in chan int) int {
	//relearn:allow ctxblock
	return <-in // want `a bare receive`
}
