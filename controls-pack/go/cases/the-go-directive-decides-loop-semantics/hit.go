//go:build go1.15

package cases // hit: loopversion

func HitEach(xs []int) (fs []func() int) {
	for _, x := range xs {
		fs = append(fs, func() int { return x })
	}
	return fs
}
