package cases

import (
	"time"

	"example.com/controls/held"
)

func Narrow(n int64) (int32, error) { return held.To[int32](n) }

func Bounds(b []byte, n uint32) bool { return len(b) >= 8 && int64(n) <= int64(len(b)-8) }

func Fraction(s float64) time.Duration { return time.Duration(s * 1.5 * float64(time.Second)) }

func Sum(a, b uint32) (uint32, error) { return held.Add(a, b) }
