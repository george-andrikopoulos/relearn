package unlock

import (
	"errors"
	"sync"
)

type box struct {
	mu sync.RWMutex
	n  int
}

func (b *box) bad(n int) error {
	b.mu.Lock()
	if n < 0 {
		return errors.New("negative") // want `b.mu, locked on line 14, is still locked`
	}
	b.n = n
	b.mu.Unlock()
	return nil
}

func (b *box) read() int {
	b.mu.RLock()
	if b.n > 0 {
		b.mu.RUnlock()
		return 1
	}
	if b.n < 0 {
		return -1 // want `b.mu, locked on line 24, is still locked`
	}
	b.mu.RUnlock()
	return 0
}

func (b *box) good(n int) error {
	b.mu.Lock()
	defer b.mu.Unlock()
	if n < 0 {
		return errors.New("negative")
	}
	return nil
}

func (b *box) byHand(n int) error {
	b.mu.Lock()
	if n < 0 {
		b.mu.Unlock()
		return errors.New("negative")
	}
	b.mu.Unlock()
	return nil
}

func (b *box) refreshHeld() int { // called with the mutex held
	b.mu.Unlock()
	b.mu.Lock()
	return b.n
}

func (c *box) waits(ch chan int) int {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.mu.Unlock()
	<-ch
	c.mu.Lock()
	if c.n == 0 {
		return 0
	}
	return c.n
}
