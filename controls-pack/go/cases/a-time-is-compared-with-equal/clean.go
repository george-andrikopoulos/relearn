package cases

import "time"

func Equal(a, b time.Time) bool { return a.Equal(b) }

func Same(a, b *time.Time) bool {
	if a == nil || b == nil {
		return a == nil && b == nil
	}
	return a.Equal(*b)
}

var Index map[int64]time.Time
