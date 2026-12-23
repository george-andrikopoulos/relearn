package cases

import (
	"errors"
	"fmt"
)

type State int

const (
	StateUnknown State = iota
	StatePending
	StateActive
)

var ErrState = errors.New("unknown state")

func ParseState(n int) (State, error) {
	switch s := State(n); s {
	case StatePending, StateActive:
		return s, nil
	case StateUnknown:
	}
	return StateUnknown, fmt.Errorf("%d: %w", n, ErrState)
}

//sumtype:decl
type Shape interface{ isShape() }

type (
	Circle struct{ R int }
	Square struct{ A int }
)

func (Circle) isShape() {}
func (Square) isShape() {}

func Area(s Shape) int {
	switch s := s.(type) {
	case Circle:
		return 3 * s.R * s.R
	case Square:
		return s.A * s.A
	}
	return 0
}
