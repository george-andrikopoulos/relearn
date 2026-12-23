package cases

type Command struct{ args []string }

func (c *Command) HitWith(x string) []string { return append(c.args, x) } // hit: appendshared

func HitExtend(a []int) []int { return append(a, -1) }

func HitOther(a, b []int) []int {
	a = append(b, 1) // hit: gocritic/appendAssign
	return a
}

type item struct{ n int }

func HitCount(items []item) {
	for _, v := range items {
		v.n++ // hit: rangecopy
	}
}
