package message

import (
	"errors"
	"fmt"
	"strings"
)

var errNotFound = errors.New("not found")

func bad(err error) error {
	if strings.Contains(err.Error(), "not found") { // want `branches on the text`
		return nil
	}
	if err.Error() == "x" { // want `branches on the text`
		return nil
	}
	switch err.Error() { // want `branches on the text`
	case "y":
	}
	return fmt.Errorf("%w", err) // want `adds nothing`
}

func good(err error) error {
	if errors.Is(err, errNotFound) || strings.Contains("a", "b") {
		return nil
	}
	fmt.Println(err.Error())
	return fmt.Errorf("read user: %w", err)
}
