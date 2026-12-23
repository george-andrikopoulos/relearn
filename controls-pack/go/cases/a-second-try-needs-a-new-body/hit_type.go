//go:build hittype

package cases

import (
	"strings"

	"example.com/controls/held"
)

// A reader does not fit in a Call, so there is nothing that a first try can use up.
var _ = held.Call{Body: strings.NewReader("order 8")} // hit: compile cannot use strings.NewReader("order 8") (value of type *strings.Reader) as []byte value
