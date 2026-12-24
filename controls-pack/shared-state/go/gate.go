package fieldcontrols

import (
	"context"
	"path/filepath"
	"strings"
	"sync"
)

// Gate is [R:a-wakeup-finds-only-those-who-sleep]: a state with its lock and its condition variable. Change is the
// only way to the state, and it wakes everybody before the lock is given back.
type Gate[T any] struct {
	mu      sync.Mutex
	changed *sync.Cond
	state   T
}

// NewGate holds the first state.
func NewGate[T any](state T) *Gate[T] {
	g := &Gate[T]{state: state}
	g.changed = sync.NewCond(&g.mu)
	return g
}

// Change runs f under the lock and wakes every waiter.
func (g *Gate[T]) Change(f func(*T)) {
	g.mu.Lock()
	defer g.mu.Unlock()
	defer g.changed.Broadcast()
	f(&g.state)
}

// Wait returns nil when test is true, or the error of ctx. test runs under the lock.
func (g *Gate[T]) Wait(ctx context.Context, test func(*T) bool) error {
	stop := context.AfterFunc(ctx, func() { g.Change(func(*T) {}) }) // under the lock, so it is not lost
	defer stop()
	g.mu.Lock()
	defer g.mu.Unlock()
	for !test(&g.state) {
		if err := ctx.Err(); err != nil {
			return err
		}
		g.changed.Wait()
	}
	return nil
}

// Under is [R:a-path-prefix-ends-at-a-separator]. Both sides must be absolute, and are cleaned here. It reads no
// disk: to open files in one folder take an os.Root, which stops links too.
func Under(path, folder string) bool {
	if !filepath.IsAbs(path) || !filepath.IsAbs(folder) {
		return false // an unset setting is not every path
	}
	rel, err := filepath.Rel(folder, path)
	return err == nil && rel != ".." && !strings.HasPrefix(rel, ".."+string(filepath.Separator))
}
