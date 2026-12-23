//go:build hittype

package cases

import "example.com/controls/cases/a-zero-value-is-a-state/ids"

var (
	_ = greet(ids.OrderID{})  // hit: compile cannot use ids.OrderID{}
	_ = greet("anna")         // hit: compile cannot use "anna"
	_ = ids.UserID("anna")    // hit: compile cannot convert "anna"
	_ = ids.UserID{v: "anna"} // hit: compile cannot refer to unexported field v
)
