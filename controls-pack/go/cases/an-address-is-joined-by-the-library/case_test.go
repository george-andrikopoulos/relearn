package cases

import (
	"net"
	"testing"
)

func TestHitJoin(t *testing.T) { // hit: test too many colons in address
	if _, _, err := net.SplitHostPort(HitJoin("::1", "80")); err != nil {
		t.Fatal(err)
	}
}

func TestCleanJoin(t *testing.T) {
	if h, _, err := net.SplitHostPort(Join("::1", "80")); err != nil || h != "::1" {
		t.Fatal(h, err)
	}
}
