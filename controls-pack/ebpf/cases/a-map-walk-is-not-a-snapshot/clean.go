package walk

import (
	"errors"

	"github.com/cilium/ebpf"
)

func prune(m *ebpf.Map) error {
	var key, value uint32
	var gone []uint32
	it := m.Iterate()
	for it.Next(&key, &value) {
		if value == 0 {
			gone = append(gone, key)
		}
	}
	if err := it.Err(); err != nil {
		return err
	}
	for _, k := range gone {
		if err := m.Delete(k); err != nil && !errors.Is(err, ebpf.ErrKeyNotExist) {
			return err
		}
	}
	return nil
}

func pruneSteps(m *ebpf.Map, it *keyIterator, keep map[string]bool) (err error) {
	var gone [][]byte
	for key := it.Next(); key != nil; key = it.Next() {
		if !keep[string(key)] {
			gone = append(gone, key)
		}
	}
	for _, key := range gone {
		err = errors.Join(err, m.Delete(key))
	}
	return err
}
