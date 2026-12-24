package walk

import "github.com/cilium/ebpf"

func prune(m *ebpf.Map) error {
	var key, value uint32
	it := m.Iterate()
	for it.Next(&key, &value) {
		if value == 0 {
			if err := m.Delete(&key); err != nil {
				return err
			}
		}
	}
	return nil
}

// cilium/cilium cef0b371c8: a tree whose keys were pruned like this kept some of them.
func pruneSteps(m *ebpf.Map, it *keyIterator, keep map[string]bool) (err error) {
	for key := it.Next(); key != nil; key = it.Next() {
		if !keep[string(key)] {
			err = m.Delete(key)
		}
	}
	return err
}
