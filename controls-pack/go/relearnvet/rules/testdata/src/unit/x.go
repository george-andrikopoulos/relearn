package unit

import "time"

type Config struct {
	Timeout      int           `json:"timeout"` // want "nothing says the unit"
	TimeoutMilli int           `json:"timeout_ms"`
	Wait         time.Duration `json:"wait"` // want "30 nanoseconds"
	Pause        time.Duration `json:"-"`
	Delay        time.Duration
	Interval     Every
}

type Every int

func retry(delay int64) {} // want "nothing says the unit"

func named(delaySeconds int64, d time.Duration) {}
