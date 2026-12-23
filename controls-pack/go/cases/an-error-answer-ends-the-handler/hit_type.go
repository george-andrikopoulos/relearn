//go:build hittype

package cases

import (
	"net/http"

	"example.com/controls/held"
)

// A held.Handler has no writer, and it has to give an answer back.
var _ held.Handler = func(r *http.Request) (held.Answer, error) {
	http.Error(w, "id is required", 400) // hit: compile undefined: w
} // hit: compile missing return
