package ids

import "errors"

type UserID struct{ v string }

func ParseUserID(s string) (UserID, error) {
	if s == "" {
		return UserID{}, errors.New("empty")
	}
	return UserID{s}, nil
}

type Options struct{ Name string }

func NewOptions() (Options, error) { return Options{}, nil }

type Instant struct{ v int }

func NewInstant() (Instant, error) { return Instant{}, nil }
func (i Instant) IsZero() bool     { return i.v == 0 }
