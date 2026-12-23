//go:build hittype

package cases

import "example.com/controls/held"

var (
	_ = held.NewClient(10)    // hit: compile not enough arguments in call to held.NewClient
	_ = held.Client{limit: 1} // hit: compile cannot refer to unexported field limit
)
