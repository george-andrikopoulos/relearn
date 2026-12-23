package cases

func HitTry(retries int, f func() error) error {
	for tries := 0; ; {
		err := f()
		if tries++; err == nil || tries >= retries {
			return err
		}
	}
}
