package recovers

import (
	"fmt"
	"runtime/debug"
)

func dropped() {
	defer func() { recover() }()     // want `the value of this recover is lost`
	defer recover()                  // want `stops nothing`
	defer func() { _ = recover() }() // want `the value of this recover is lost`
	defer func() {
		if recover() != nil { // want `the value of this recover is lost`
			return
		}
	}()
	defer func() {
		if r := recover(); r != nil { // want `the value of this recover is lost`
			fmt.Println("went wrong")
		}
	}()
}

func kept() (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("panic: %v\n%s", r, debug.Stack())
		}
	}()
	return nil
}
