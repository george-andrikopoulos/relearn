package held

import (
	"fmt"
	"path"
	"strings"
	"sync/atomic"
	"time"
)

// Period is a time.Duration in a setting. Its text is "30s", and a bare 30 is refused.
//
//	[R:a-duration-keeps-its-unit]
type Period time.Duration

// UnmarshalText reads what time.ParseDuration reads.
func (p *Period) UnmarshalText(b []byte) error {
	d, err := time.ParseDuration(string(b))
	if err != nil {
		return fmt.Errorf("period: %w", err)
	}
	*p = Period(d)
	return nil
}

// MarshalText writes the same form.
func (p Period) MarshalText() ([]byte, error) { return []byte(time.Duration(p).String()), nil }

// Instant is a time that several goroutines share. It is no number, so its unit cannot be confused.
// Its zero value gives the zero time.
//
//	[R:a-duration-keeps-its-unit]
type Instant struct{ v atomic.Pointer[time.Time] }

// Store keeps t.
func (i *Instant) Store(t time.Time) { i.v.Store(&t) }

// Load gives the last time, or the zero time.
func (i *Instant) Load() time.Time {
	if t := i.v.Load(); t != nil {
		return *t
	}
	return time.Time{}
}

// GuestPath is a name on another system: in a container, a bucket or an archive. It has slashes everywhere.
//
//	[R:filepath-is-for-this-machine-only]
type GuestPath struct{ v string }

// Guest joins the parts with slashes, and refuses a part that has a backslash.
func Guest(parts ...string) (GuestPath, error) {
	p := path.Join(parts...)
	if strings.Contains(p, `\`) {
		return GuestPath{}, fmt.Errorf("path %q has a backslash: %w", p, ErrRange)
	}
	return GuestPath{p}, nil
}

func (g GuestPath) String() string { return g.v }

// Items splits an optional setting at its commas. An empty text has no items, and neither has "a,,b" an empty one.
//
//	[R:an-empty-string-splits-into-one-element]
func Items(s string) (items []string) {
	for x := range strings.SplitSeq(s, ",") {
		if x = strings.TrimSpace(x); x != "" {
			items = append(items, x)
		}
	}
	return items
}
