package cases

import (
	"time"

	"example.com/controls/cases/a-zero-value-is-a-state/ids"
)

func HitEmpty() string { return greet(ids.UserID{}) } // hit: noliteral

func HitMap() {
	var m map[string]int
	m["a"] = 1 // hit: staticcheck/SA5000 govet/nilness
}

func HitTime(a, b time.Time) bool { return a == b } // hit: staticcheck/QF1009
