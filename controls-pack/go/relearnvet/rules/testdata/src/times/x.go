package times

import (
	"reflect"
	"time"
)

type row struct {
	at time.Time
	n  int
}

type index map[time.Time]int // want "several keys"

var nested map[row]int // want "several keys"

var fine map[int64]time.Time

func eq(a, b row) bool { return a == b } // want "this struct holds a time"

func ptr(a, b *time.Time) bool { return a != b } // want "two addresses"

func deep(a, b row) bool { return reflect.DeepEqual(a, b) } // want "DeepEqual"

func ok(a, b row, p *time.Time) bool { return a.at.Equal(b.at) && a.n == b.n && p != nil }

func rows(a, b *row) bool { return a == b }
