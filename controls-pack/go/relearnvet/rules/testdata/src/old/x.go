//go:build go1.21

package old // want `this file is go1.21`

func f(xs []int) (fs []func() int) {
	for _, x := range xs {
		fs = append(fs, func() int { return x })
	}
	return fs
}
