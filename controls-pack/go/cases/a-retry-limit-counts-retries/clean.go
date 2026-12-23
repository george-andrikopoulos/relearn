package cases

import "time"

func Try(retries int, f func() error) error {
	err := f()
	for range retries {
		if err == nil {
			return nil
		}
		time.Sleep(time.Second)
		err = f()
	}
	return err
}
