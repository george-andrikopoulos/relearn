package cases

import (
	"math/big"
	"testing"
	"testing/quick"

	"example.com/controls/held"
)

func TestHitSum(t *testing.T) { // hit: test #1: failed on input
	if err := quick.Check(func(a, b uint32) bool { return uint64(HitSum(a|1<<31, b|1<<31)) == uint64(a|1<<31)+uint64(b|1<<31) }, nil); err != nil {
		t.Fatal(err)
	}
}

// exact compares a checked operation with math/big: right when it fits, an error when it does not.
func exact[T held.Integer](op func(a, b T) (T, error), want func(z, x, y *big.Int) *big.Int, wide func(T) *big.Int) func(a, b T) bool {
	return func(a, b T) bool {
		got, err := op(a, b)
		w := want(new(big.Int), wide(a), wide(b))
		fits := wide(T(w.Int64())).Cmp(w) == 0 || w.IsUint64() && wide(T(w.Uint64())).Cmp(w) == 0
		return fits == (err == nil) && (err != nil || wide(got).Cmp(w) == 0)
	}
}

func TestCleanOps(t *testing.T) {
	s8 := func(v int8) *big.Int { return big.NewInt(int64(v)) }
	u8 := func(v uint8) *big.Int { return big.NewInt(int64(v)) }
	for a := range 256 {
		for b := range 256 {
			for name, ok := range map[string]bool{
				"add int8":  exact(held.Add[int8], (*big.Int).Add, s8)(int8(a), int8(b)),
				"sub int8":  exact(held.Sub[int8], (*big.Int).Sub, s8)(int8(a), int8(b)),
				"mul int8":  exact(held.Mul[int8], (*big.Int).Mul, s8)(int8(a), int8(b)),
				"add uint8": exact(held.Add[uint8], (*big.Int).Add, u8)(uint8(a), uint8(b)),
				"sub uint8": exact(held.Sub[uint8], (*big.Int).Sub, u8)(uint8(a), uint8(b)),
				"mul uint8": exact(held.Mul[uint8], (*big.Int).Mul, u8)(uint8(a), uint8(b)),
			} {
				if !ok {
					t.Fatalf("%s of the bytes %d and %d", name, a, b)
				}
			}
		}
	}
	narrow := func(n int64) bool {
		v, err := Narrow(n)
		return (err == nil) == (n >= -1<<31 && n < 1<<31) && (err != nil || int64(v) == n)
	}
	sign := func(n int64) bool {
		v, err := held.To[uint64](n)
		return (err == nil) == (n >= 0) && (err != nil || v == uint64(n))
	}
	for _, f := range []func(int64) bool{narrow, sign} {
		if err := quick.Check(f, nil); err != nil {
			t.Fatal(err)
		}
		for _, n := range []int64{-1 << 63, -1<<31 - 1, -1 << 31, -1, 0, 1<<31 - 1, 1 << 31, 1<<63 - 1} {
			if !f(n) {
				t.Fatal(n)
			}
		}
	}
}
