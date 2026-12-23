package cases

import (
	"bytes"
	"io"
)

type myErr struct{}

func (*myErr) Error() string { return "x" }

func HitCheck(bad bool) error {
	var e *myErr
	if bad {
		e = &myErr{}
	}
	return e // hit: typednil
}

func HitNever() error {
	var e *myErr
	return e // hit: typednil
}

func HitCompare() bool { return HitCheck(false) != nil } // hit: staticcheck/SA4023

func HitWriter(verbose bool) (int, error) {
	var b *bytes.Buffer
	if verbose {
		b = new(bytes.Buffer)
	}
	return io.WriteString(b, "x") // hit: typednil
}
