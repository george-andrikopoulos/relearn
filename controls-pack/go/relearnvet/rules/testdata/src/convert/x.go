package convert

import "errors"

type State int

const (
	Unknown State = iota
	Pending
	Active
)

type job struct{ s State }

func bad(n int) job { return job{State(n)} } // want `any number becomes a State`

func constant() State { return State(42) } // want `not one of the constants of State`

func set(j *job) { j.s = 7 } // want `7 is not one of the constants of State`

func parse(n int) (State, error) {
	if n < 0 || n > int(Active) {
		return 0, errors.New("unknown state")
	}
	return State(n), nil
}

type late int

const (
	early late = iota + 1
	later
)

func parseLate(n int) (late, error) {
	if n > 2 {
		return 0, errors.New("no")
	}
	return late(n), nil
}

func next(s State) bool { return s == Pending || s+1 == Active }
