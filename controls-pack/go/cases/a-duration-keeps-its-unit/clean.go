package cases

import (
	"time"

	"example.com/controls/held"
)

type Config struct {
	Timeout held.Period `json:"timeout"`
}

type Request struct{ stepMillis int64 }

func (r Request) Step() time.Duration { return time.Duration(r.stepMillis) * time.Millisecond }

func Wait(d time.Duration) string { return d.String() }
