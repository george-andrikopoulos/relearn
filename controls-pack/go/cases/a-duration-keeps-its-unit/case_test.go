package cases

import (
	"encoding/json"
	"testing"
	"time"

	"example.com/controls/held"
)

func TestHitConfig(t *testing.T) { // hit: test 30 was read as 30ns
	var c HitConfig
	if err := json.Unmarshal([]byte(`{"every":30}`), &c); err == nil {
		t.Fatalf("30 was read as %v", c.Every)
	}
}

func TestCleanConfig(t *testing.T) {
	var c Config
	if err := json.Unmarshal([]byte(`{"timeout":"30s"}`), &c); err != nil || time.Duration(c.Timeout) != 30*time.Second {
		t.Fatal(c, err)
	}
	if err := json.Unmarshal([]byte(`{"timeout":30}`), &c); err == nil {
		t.Fatal("a number without a unit was accepted")
	}
	var i held.Instant
	if !i.Load().IsZero() {
		t.Fatal("the zero Instant is not the zero time")
	}
	now := time.Now()
	if i.Store(now); !i.Load().Equal(now) {
		t.Fatal(i.Load())
	}
}
