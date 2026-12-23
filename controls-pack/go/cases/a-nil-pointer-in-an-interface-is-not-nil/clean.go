package cases

func Check(bad bool) error {
	if bad {
		return &myErr{}
	}
	return nil
}
