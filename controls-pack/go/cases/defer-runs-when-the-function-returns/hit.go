package cases

import (
	"fmt"
	"os"
	"time"
)

func HitLoop(paths []string) error {
	for _, p := range paths {
		f, err := os.Open(p)
		if err != nil {
			return err
		}
		if f != nil {
			defer f.Close() // hit: gocritic/deferInLoop errcheck
		}
	}
	return nil
}

func HitLost(p string) error {
	f, err := os.Create(p)
	if err != nil {
		return err
	}
	defer func() { _ = f.Close() }() // hit: errcheck
	_, err = f.WriteString("x")
	return err
}

func HitTime() {
	start := time.Now()
	defer fmt.Println(time.Since(start)) // hit: govet/defers
}

func HitArgument() (err error) {
	defer report(err) // hit: deferarg
	_, err = os.Stat("x")
	return err
}

func report(err error) { fmt.Println(err) }
