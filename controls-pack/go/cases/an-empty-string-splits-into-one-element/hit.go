package cases

import (
	"os"
	"strings"
)

func HitPeers() []string { return strings.Split(os.Getenv("PEERS"), ",") } // hit: splitempty

func HitEach(s string, use func(string)) {
	for _, x := range strings.Split(s, ",") { // hit: splitempty
		use(x)
	}
}
