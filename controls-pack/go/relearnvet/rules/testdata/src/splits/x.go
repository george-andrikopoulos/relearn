package splits

import (
	"flag"
	"os"
	"strings"
)

var peers = flag.String("peers", "", "")

func f(s, tested, skipped string) (out []string) {
	out = strings.Split(os.Getenv("PEERS"), ",") // want "one empty item"
	out = strings.Split(*peers, ",")             // want "one empty item"
	for _, x := range strings.Split(s, ",") {    // want "one empty item"
		out = append(out, x)
	}
	if tested == "" {
		return nil
	}
	for _, x := range strings.Split(tested, ",") {
		out = append(out, x)
	}
	for _, x := range strings.Split(skipped, ",") {
		if x == "" {
			continue
		}
		out = append(out, x)
	}
	for _, x := range strings.Split(s, "/") {
		out = append(out, x)
	}
	return strings.FieldsFunc(s, func(r rune) bool { return r == ',' })
}
