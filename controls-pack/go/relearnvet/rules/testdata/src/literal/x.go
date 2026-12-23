package literal

import (
	"errors"

	"ids"
)

func bad() (ids.UserID, *ids.UserID) {
	return ids.UserID{}, new(ids.UserID) // want `ids.UserID{} was never checked; call ids.ParseUserID` `new\(ids.UserID\) was never checked`
}

func good() (ids.UserID, error) {
	_ = ids.Options{}
	_ = ids.Instant{}
	if len("x") > 1 {
		return ids.UserID{}, errors.New("no")
	}
	return ids.ParseUserID("a")
}
