package decode

import "errors"

type State int

const (
	Unknown State = iota
	Pending
)

type Safe int

const (
	SafeUnknown Safe = iota
	SafePending
)

func (s *Safe) UnmarshalText(b []byte) error { return errors.New("no") }

type wire struct {
	S State  `json:"state"` // want `any number into this State`
	P *State `yaml:"p"`     // want `any number into this State`
	T Safe   `json:"safe"`
	U State  `json:"-"`
	V State
}
