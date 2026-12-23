//go:build hittype

package cases

import "example.com/controls/held"

func hitWrite(l held.List[int]) {
	l.At(0) = 1      // hit: compile cannot assign to l.At(0)
	_ = append(l, 1) // hit: compile invalid append: argument must be a slice
	l.items[0] = 1   // hit: compile l.items undefined
}
