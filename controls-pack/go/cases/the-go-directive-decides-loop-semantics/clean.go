package cases

func Each(xs []int) (fs []func() int) {
	for _, x := range xs {
		fs = append(fs, func() int { return x })
	}
	return fs
}
