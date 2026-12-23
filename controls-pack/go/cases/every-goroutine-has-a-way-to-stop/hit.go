package cases

import (
	"context"
	"sync"
	"time"
)

func HitLeak(ctx context.Context) <-chan int {
	ch := make(chan int)
	go func() { ch <- 1 }() // hit: rawgo ctxblock
	return ch
}

func HitAdd(f func()) {
	var wg sync.WaitGroup
	go func() { wg.Add(1); defer wg.Done(); f() }() // hit: govet/waitgroup staticcheck/SA2000 rawgo
	wg.Wait()
}

func HitDeaf(ctx context.Context, work func()) {
	for ctx != nil {
		time.Sleep(time.Minute) // hit: ctxblock
		work()
	}
}
