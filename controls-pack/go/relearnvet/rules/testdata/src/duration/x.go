package duration

import "time"

func bad(f float64) time.Duration { return time.Duration(f*1.5) * time.Second } // want `drops the fraction`

func good(f float64, n int) time.Duration {
	return time.Duration(f*float64(time.Second)) + time.Duration(n)*time.Second
}
