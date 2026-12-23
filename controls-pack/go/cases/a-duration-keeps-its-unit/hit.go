package cases

import "time"

type HitConfig struct {
	Timeout int           `json:"timeout"` // hit: timeunit
	Every   time.Duration `json:"every"`   // hit: timeunit
}

func HitPause(delay int64) time.Duration { // hit: timeunit
	return time.Duration(delay) * time.Second
}
