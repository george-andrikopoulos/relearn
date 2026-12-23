// Package ids holds a value that only its constructor makes.
package ids

import (
	"errors"
	"fmt"
)

// ErrMalformed says that the text is no user ID.
var ErrMalformed = errors.New("malformed")

// UserID names a user.
type UserID struct{ v string }

// ParseUserID is the only way to a valid UserID.
func ParseUserID(s string) (UserID, error) {
	if s == "" {
		return UserID{}, fmt.Errorf("user id %q: %w", s, ErrMalformed)
	}
	return UserID{s}, nil
}

func (u UserID) String() string { return u.v }

// OrderID names an order.
type OrderID struct{ v string }

// ParseOrderID is the only way to a valid OrderID.
func ParseOrderID(s string) (OrderID, error) {
	if s == "" {
		return OrderID{}, fmt.Errorf("order id %q: %w", s, ErrMalformed)
	}
	return OrderID{s}, nil
}
