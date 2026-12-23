package cases

import (
	"slices"
	"testing"

	"example.com/controls/held"
)

func TestHitPeers(t *testing.T) { // hit: test no setting gave 1 peers
	t.Setenv("PEERS", "")
	if p := HitPeers(); len(p) != 0 {
		t.Fatalf("no setting gave %d peers", len(p))
	}
}

func TestCleanPeers(t *testing.T) {
	t.Setenv("PEERS", "")
	if p := Peers(); len(p) != 0 {
		t.Fatalf("no setting gave %d peers", len(p))
	}
	if got := held.Items(" a,,b, "); !slices.Equal(got, []string{"a", "b"}) {
		t.Fatal(got)
	}
}
