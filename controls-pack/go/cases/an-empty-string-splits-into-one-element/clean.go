package cases

import (
	"os"

	"example.com/controls/held"
)

func Peers() []string { return held.Items(os.Getenv("PEERS")) }
