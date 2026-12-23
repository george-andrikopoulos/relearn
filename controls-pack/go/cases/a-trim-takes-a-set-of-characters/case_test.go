package cases

import "testing"

func TestHitSuffix(t *testing.T) { // hit: test got "ma"
	if got := HitSuffix("mason.json"); got != "mason" {
		t.Fatalf("got %q", got)
	}
}

func TestCleanSuffix(t *testing.T) {
	if got := Suffix("mason.json"); got != "mason" {
		t.Fatalf("got %q", got)
	}
}
