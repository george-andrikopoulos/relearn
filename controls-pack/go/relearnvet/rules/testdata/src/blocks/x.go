package blocks

import (
	"sync"
	"time"
)

type box struct {
	mu sync.Mutex
	ch chan int
	wg sync.WaitGroup
}

func (b *box) bad() {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.ch <- 1               // want `a channel send with b.mu held`
	time.Sleep(time.Second) // want `time.Sleep with b.mu held`
	b.wg.Wait()             // want `b.wg.Wait with b.mu held`
	select {                // want `a select that waits with b.mu held`
	case <-b.ch:
	}
}

func (b *box) good() {
	b.mu.Lock()
	select {
	case b.ch <- 1:
	default:
	}
	b.mu.Unlock()
	b.ch <- 1
}
