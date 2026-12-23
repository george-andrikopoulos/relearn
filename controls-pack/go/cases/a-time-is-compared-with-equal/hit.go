package cases

import (
	"reflect"
	"time"
)

type hitRow struct{ at time.Time }

func HitEqual(a, b time.Time) bool { return a == b } // hit: staticcheck/QF1009

func HitStruct(a, b hitRow) bool { return a == b } // hit: timekey

func HitDeep(a, b hitRow) bool { return reflect.DeepEqual(a, b) } // hit: timekey

func HitPointer(a, b *time.Time) bool { return a == b } // hit: timekey

var HitIndex map[time.Time]int // hit: timekey
