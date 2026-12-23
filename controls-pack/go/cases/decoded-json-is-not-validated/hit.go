package cases

import (
	"encoding/json"
	"fmt"
	"strings"
)

type HitUser struct {
	Age  int    `json:"age"`
	Name string `json:"omitempty"` // hit: jsontag
}

func HitDecode(s string) (u HitUser, err error) {
	if err := json.Unmarshal([]byte(s), &u); err != nil { // hit: forbidigo
		return u, fmt.Errorf("decode: %w", err)
	}
	return u, nil
}

func HitStream(s string) (u HitUser, err error) {
	return u, json.NewDecoder(strings.NewReader(s)).Decode(&u) // hit: forbidigo
}
