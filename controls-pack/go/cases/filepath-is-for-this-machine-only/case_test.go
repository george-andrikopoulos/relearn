package cases

import (
	"testing"

	"example.com/controls/held"
)

func TestCleanGuest(t *testing.T) {
	if p, err := held.Guest("var", "lib", "etcd"); err != nil || mount(p) != "type=bind,dst=var/lib/etcd" {
		t.Fatal(p, err)
	}
	if _, err := held.Guest(`var\lib`); err == nil {
		t.Fatal("a backslash was accepted")
	}
}
