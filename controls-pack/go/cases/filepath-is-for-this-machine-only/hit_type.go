//go:build hittype

package cases

import (
	"path/filepath"

	"example.com/controls/held"
)

var (
	_ = mount(filepath.Join("var", "lib"))          // hit: compile cannot use filepath.Join("var", "lib")
	_ = held.GuestPath(filepath.Join("var", "lib")) // hit: compile cannot convert filepath.Join("var", "lib")
)
