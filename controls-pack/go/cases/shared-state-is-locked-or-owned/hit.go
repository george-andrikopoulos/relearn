package cases

import (
	"sync"
	"sync/atomic"
)

type HitCounter struct {
	mu sync.RWMutex
	m  map[string]int
	ch chan int
}

func (c *HitCounter) Racy(k string) { c.m[k]++ }

func HitCopy(c HitCounter) int { return len(c.m) } // hit: govet/copylocks

func (c *HitCounter) HitPath(k string) bool {
	c.mu.Lock()
	if c.m == nil {
		return false // hit: unlockpath
	}
	c.m[k]++
	c.mu.Unlock()
	return true
}

func (c *HitCounter) Len() int {
	c.mu.RLock()
	defer c.mu.RUnlock()
	return len(c.m)
}

func (c *HitCounter) HitAgain() bool {
	c.mu.RLock()
	defer c.mu.RUnlock()
	return c.Len() > 0 // hit: relock
}

func (c *HitCounter) HitSend(k string) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.ch <- c.m[k] // hit: lockedblock
}

type hitStats struct {
	on bool
	n  int64 // on a 32-bit system this is not a multiple of 8 bytes
}

func HitAtomic(s *hitStats) int64 { return atomic.AddInt64(&s.n, 1) } // hit: forbidigo
