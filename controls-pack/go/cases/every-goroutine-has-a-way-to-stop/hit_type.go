//go:build hittype

package cases

import "example.com/controls/held"

var _ = held.Run(nil, 8, func(s *held.Scope) error { return nil }) // hit: compile cannot use func(s *held.Scope) error
var _ = held.Scope{slots: nil}                                     // hit: compile cannot refer to unexported field slots
