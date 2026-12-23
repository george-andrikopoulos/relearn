package nilptr

import (
	"bytes"
	"io"
)

type myErr struct{}

func (*myErr) Error() string { return "x" }

func find(ok bool) *myErr { // want find:"may return a nil pointer"
	if ok {
		return &myErr{}
	}
	return nil
}

func variable(bad bool) error {
	var e *myErr
	if bad {
		e = &myErr{}
	}
	return e // want `can be a nil pointer`
}

func fromCall() error { return find(true) } // want `can be a nil pointer`

func argument(w bool) {
	var b *bytes.Buffer
	if w {
		b = new(bytes.Buffer)
	}
	write(b) // want `can be a nil pointer`
}

func write(io.Writer) {}

func literal(bad bool) error {
	if bad {
		return &myErr{}
	}
	return nil
}

func tested() error {
	if e := find(true); e != nil {
		return e
	}
	return nil
}

func early() error {
	e := find(true)
	if e == nil {
		return nil
	}
	return e
}
