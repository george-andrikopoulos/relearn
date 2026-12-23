package cases

import (
	"errors"
	"strings"

	"example.com/controls/held"
)

type User struct {
	ID   int64   `json:"id"`
	Age  int     `json:"age"`
	Nick *string `json:"nick"`
	Home address `json:"home"`
	Tags []tag   `json:"tags,omitempty"`
}

type address struct {
	City string `json:"city"`
}

type tag struct {
	K string `json:"k"`
}

func (u *User) Check() error {
	if u.Age < 0 {
		return errors.New("age is negative")
	}
	return nil
}

func Decode(s string) (User, error) { return held.Decode[User](strings.NewReader(s), 1<<16) }
