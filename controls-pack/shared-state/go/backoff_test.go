package fieldcontrols

import (
	"math"
	"math/big"
	"sync"
	"testing"
	"time"
)

type waitFunc func(first, limit time.Duration, attempt uint) time.Duration

// broken returns "" when the law holds: the exact capped double, computed with big numbers.
func broken(w waitFunc, first, limit time.Duration, n uint) bool {
	want := new(big.Int).Lsh(big.NewInt(int64(first)), min(n, 200))
	if l := big.NewInt(int64(limit)); want.Cmp(l) > 0 {
		want = l
	}
	return int64(w(first, limit, n)) != want.Int64()
}

func FuzzWait(f *testing.F) {
	f.Add(int64(100*time.Millisecond), int64(30*time.Second), uint(37))
	f.Add(int64(1), int64(math.MaxInt64), uint(math.MaxUint))
	f.Fuzz(func(t *testing.T, a, b int64, n uint) {
		if a <= 0 || b <= 0 {
			t.Skip()
		}
		if broken(Wait, time.Duration(a), time.Duration(b), n) {
			t.Fatalf("%v %v %d -> %v", time.Duration(a), time.Duration(b), n, Wait(time.Duration(a), time.Duration(b), n))
		}
	})
}

// ruleExample is the function printed in the rule on 2026-12-23.
func ruleExample(base, maxWait time.Duration, attempt uint) time.Duration {
	d := base
	for range attempt {
		if d *= 2; d >= maxWait {
			return maxWait
		}
	}
	return d
}

func TestTheRuleExample(t *testing.T) {
	for _, c := range []struct {
		name         string
		first, limit time.Duration
		n            uint
	}{
		{"usual", 100 * time.Millisecond, 30 * time.Second, 1000},
		{"no limit, spelled MaxInt64", 100 * time.Millisecond, math.MaxInt64, 37},
		{"no limit, 64 times", 100 * time.Millisecond, math.MaxInt64, 64},
		{"base above limit, attempt 0", time.Minute, time.Second, 0},
	} {
		t.Logf("%-28s rule %v  Wait %v  rule broken: %v", c.name, ruleExample(c.first, c.limit, c.n),
			Wait(c.first, c.limit, c.n), broken(ruleExample, c.first, c.limit, c.n))
	}
	if !broken(ruleExample, 100*time.Millisecond, math.MaxInt64, 37) {
		t.Fatal("the law did not find it")
	}
}

func TestShiftThenCompareIsFound(t *testing.T) {
	shift := func(first, limit time.Duration, n uint) time.Duration { return min(first<<n, limit) }
	if !broken(shift, 100*time.Millisecond, 30*time.Second, 37) {
		t.Fatal("the law did not find it")
	}
}

func TestEveryWaiterHears(t *testing.T) {
	jobs := make(chan *Job[int, int], 8)
	var replies []<-chan Result[int]
	for i := range 5 {
		j, r := NewJob[int, int](i)
		jobs <- j
		replies = append(replies, r)
	}
	close(jobs)
	go func() {
		defer func() { _ = recover() }()
		Work(jobs, func(i int) (int, error) {
			if i == 2 {
				panic("planted")
			}
			return i * 10, nil
		})
	}()
	for i, r := range replies {
		select {
		case got := <-r:
			if (i < 2) != (got.Err == nil) {
				t.Fatalf("job %d: %+v", i, got)
			}
		case <-time.After(5 * time.Second):
			t.Fatalf("job %d: nobody answered", i)
		}
	}
}

func TestTheListenerMayTakeTheLock(t *testing.T) {
	var mu sync.Mutex
	n := 0
	done := make(chan struct{})
	go func() {
		Locked(&mu, func() func() {
			n++
			return func() { Locked(&mu, func() func() { n++; return nil }) }
		})
		close(done)
	}()
	select {
	case <-done:
	case <-time.After(5 * time.Second):
		t.Fatal("deadlock")
	}
	if n != 2 {
		t.Fatal(n)
	}
}

// ruleExampleFixed is the example as edits.cjs corrects it.
func ruleExampleFixed(base, maxWait time.Duration, attempt uint) time.Duration {
	d := min(base, maxWait)
	for range attempt {
		if d > maxWait/2 {
			return maxWait
		}
		d *= 2
	}
	return d
}

func TestTheCorrectedRuleExample(t *testing.T) {
	for _, first := range []time.Duration{1, time.Microsecond, 100 * time.Millisecond, time.Hour, math.MaxInt64} {
		for _, limit := range []time.Duration{1, time.Second, 30 * time.Second, math.MaxInt64 - 1, math.MaxInt64} {
			for _, n := range []uint{0, 1, 36, 37, 40, 62, 63, 64, 1000, math.MaxUint} {
				if broken(ruleExampleFixed, first, limit, n) {
					t.Fatalf("%v %v %d -> %v", first, limit, n, ruleExampleFixed(first, limit, n))
				}
			}
		}
	}
}
