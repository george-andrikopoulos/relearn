package cases

import (
	"slices"

	"example.com/controls/held"
)

type Plan struct{ args held.List[string] }

func NewPlan(args ...string) Plan { return Plan{held.ListOf(args...)} }

func (p Plan) With(x string) Plan { return Plan{p.args.With(x)} }

func Extend(a []int) []int { return slices.Concat(a, []int{-1}) }

func Count(items []item) {
	for i := range items {
		items[i].n++
	}
}
