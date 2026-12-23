// Package old is a module of its own, because the go line of its go.mod is the mistake.
package old // hit: loopversion

func HitEach(xs []int) (fs []func() int) {
	for _, x := range xs {
		fs = append(fs, func() int { return x })
	}
	return fs
}
