package relocks

import "sync"

type box struct {
	mu, other sync.RWMutex
	n         int
}

func (b *box) Len() int {
	b.mu.RLock()
	defer b.mu.RUnlock()
	return b.n
}

func (b *box) indirect() { b.refresh() }

func (b *box) refresh() {
	b.mu.Lock()
	b.n++
	b.mu.Unlock()
}

func (b *box) bad() int {
	b.mu.RLock()
	defer b.mu.RUnlock()
	return b.Len() // want `b.Len takes b.mu, which has been held since line 25`
}

func (b *box) far() {
	b.mu.Lock()
	b.indirect() // want `b.indirect takes b.mu`
	b.mu.Unlock()
}

func (b *box) good(c *box) int {
	b.mu.Lock()
	b.n++
	b.mu.Unlock()
	b.other.Lock()
	defer b.other.Unlock()
	go b.Len()
	return b.Len()
}

func (b *box) another(c *box) int {
	b.mu.Lock()
	defer b.mu.Unlock()
	return c.Len()
}
