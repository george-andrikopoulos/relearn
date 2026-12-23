package relocks

import "sync"

// After syncthing d324b2ac.
type meta struct {
	mut     sync.RWMutex
	created int64
}

func (m *meta) Created() int64 { m.mut.RLock(); defer m.mut.RUnlock(); return m.created }
func (m *meta) marshal() int64 { return m.Created() }
func (m *meta) toDB() int64 {
	m.mut.RLock()
	defer m.mut.RUnlock()
	return m.marshal() // want "takes m.mut"
}
func (m *meta) free() int64 { return m.marshal() }
