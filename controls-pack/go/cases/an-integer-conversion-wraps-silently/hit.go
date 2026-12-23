package cases

import "time"

func HitNarrow(n int64) int32 { return int32(n) } // hit: gosec/G115

func HitBounds(b []byte, n uint32) bool { return uint32(len(b)) >= 8+n } // hit: lenoverflow gosec/G115

func HitSigned(b []byte, n uint64) bool { return len(b) < int(n) } // hit: lenoverflow gosec/G115

func HitDouble(d time.Duration) time.Duration { return d * time.Second } // hit: durationcheck

func HitFraction(s float64) time.Duration { return time.Duration(s*1.5) * time.Second } // hit: floatduration

func HitSum(a, b uint32) uint32 { return a + b }
